//! The companion consumes the same samples as the stock overlay. Never
//! perform pipe I/O on the present, advisor or settings threads.
use super::{BuildProgress as Progress, places::Place};
use larp_overlay::PerfView;
use std::fmt::Write as _;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Default, Clone)]
struct Pending {
    metrics: Option<(u32, String)>,
    progress: Option<Progress>,
    notice: Option<String>,
    changed: bool,
}
static WORK: Mutex<Pending> = Mutex::new(Pending {
    metrics: None,
    progress: None,
    notice: None,
    changed: false,
});
static WAKE: Condvar = Condvar::new();
static SENT: AtomicU8 = AtomicU8::new(0);
static MENU: AtomicBool = AtomicBool::new(false);
const HUD: u8 = 1;
const BUILD: u8 = 2;
const NOTICE: u8 = 4;

pub(super) fn suppressed(place: Place, embedded: bool) -> bool {
    let flag = match place {
        Place::Corner => HUD,
        Place::Top => BUILD,
        Place::Alert => NOTICE,
        Place::Middle => return false,
    };
    (embedded || !crate::exclusive::active()) && SENT.load(Ordering::Acquire) & flag != 0
}
fn enqueue(edit: impl FnOnce(&mut Pending)) {
    static STARTED: OnceLock<bool> = OnceLock::new();
    if cfg!(test)
        || !*STARTED.get_or_init(|| {
            std::thread::Builder::new()
                .name("hud-output".into())
                .spawn(worker)
                .is_ok()
        })
    {
        return;
    }
    let mut work = WORK.lock().unwrap_or_else(|e| e.into_inner());
    edit(&mut work);
    work.changed = true;
    WAKE.notify_one();
}
pub(super) fn menu(open: bool) {
    MENU.store(open, Ordering::Release);
    enqueue(|_| {});
}
pub(super) fn menu_open() -> bool {
    MENU.load(Ordering::Acquire)
}
pub(crate) fn progress(value: Option<Progress>) {
    enqueue(|w| w.progress = value);
}
pub(super) fn notice(value: Option<String>) {
    enqueue(|w| w.notice = value);
}
pub(super) fn metrics(view: Option<(u32, &PerfView)>) {
    let packet = view.map(|(session, v)| (session % 4, hud_packet(session, v)));
    enqueue(|w| w.metrics = packet);
}

// Same pooling rule as larp-overlay's graph. Preserve spikes above 1.5x
// median (at least 30 ms), smooth ordinary frame-to-frame variation.
fn graph(msg: &mut String, frames: &[f32]) {
    let raw: Vec<_> = frames
        .iter()
        .copied()
        .filter(|v| v.is_finite() && *v >= 0.0)
        .collect();
    let n = raw.len();
    if n == 0 {
        return;
    }
    let mut sorted = raw.clone();
    sorted.sort_unstable_by(f32::total_cmp);
    let threshold = 30f32.max(1.5 * (sorted[n / 2] * 0.5 + sorted[(n - 1) / 2] * 0.5));
    let count = n.min(81);
    let buckets: Vec<_> = (0..count)
        .map(|i| {
            let slice = &raw[i * n / count..(i + 1) * n / count];
            let peak = slice.iter().copied().fold(0.0, f32::max);
            if peak > threshold {
                peak
            } else {
                slice.iter().sum::<f32>() / slice.len() as f32
            }
        })
        .collect();
    let limit = buckets.iter().copied().fold(threshold * 1.6, f32::max);
    msg.push_str("\tgraph=");
    for value in buckets {
        let _ = write!(msg, "{:02x}", (value / limit * 255.0).round() as u8);
    }
}
fn hud_packet(session: u32, view: &PerfView) -> String {
    let mut msg = format!("F9\t{}\t{}", session % 4, super::panel_scale());
    if let Some(v) = view.fps {
        let _ = write!(msg, "\tfps={v:.0}");
    }
    if let Some(v) = view.frame_ms {
        let _ = write!(msg, "\tms={v:.1}");
    }
    if let Some(fg) = &view.frame_generation {
        let _ = write!(msg, "\tfg={:.0}", fg.fps);
    }
    if let Some(([w, h], [ow, oh])) = view.render {
        let _ = write!(msg, "\tRender={w}x{h} > {ow}x{oh}");
    }
    if let Some(low) = &view.lows {
        for (k, v) in [
            ("1% low", low.one_percent_ms),
            ("0.1% low", low.tenth_percent_ms),
            ("longest", low.longest_ms),
        ] {
            if v > 0.0 {
                let _ = write!(msg, "\t{k}={:.0} fps {v:.1} ms", 1000.0 / v);
            }
        }
    }
    if let Some(full) = &view.full {
        graph(&mut msg, &view.frames_ms);
        let _ = write!(msg, "\tlimit={}", super::advisor::pc_limiter());
        if let Some(gpu) = full.gpu_percent {
            let _ = write!(msg, "\tGPU={gpu:.0}%");
        }
        if let Some(cpu) = full.cpu {
            let _ = write!(msg, "\tCPU={:.0}% PC {:.0}%", cpu.own, cpu.pc);
        }
        let gb = |v: u64| v as f64 / 1073741824.0;
        if let Some(v) = &full.vram {
            let _ = write!(
                msg,
                "\tVRAM=used {:.1}\tDXGI budget={:.1}",
                gb(v.used),
                gb(v.budget)
            );
        }
        let _ = write!(msg, "\tRAM={:.1}", gb(full.ram));
    }
    msg
}
fn packet(state: Pending, menu: bool) -> (String, u8) {
    let (mode, mut msg) = state
        .metrics
        .unwrap_or_else(|| (0, format!("F9\t0\t{}", super::panel_scale())));
    let mut sent = if mode > 0 { HUD } else { 0 };
    if let Some(Progress {
        made,
        total,
        pressure,
        headline,
        detail,
        meter,
    }) = state.progress
    {
        sent |= BUILD;
        let _ = write!(
            msg,
            "\tbuild={made}/{total}\tphase={headline}\tmeter={}",
            u8::from(meter)
        );
        if let Some(line) = detail {
            let _ = write!(msg, "\tdetail={line}");
        }
        if let Some((kind, slots)) = pressure {
            let _ = write!(msg, "\tpressure={kind}/{slots}");
        }
    }
    if let Some(note) = state.notice
        && !menu
    {
        sent |= NOTICE;
        if mode != 3 {
            let _ = write!(msg, "\tnotice={note}");
        }
    }
    if sent == 0 {
        return ("HIDE\n".into(), 0);
    }
    msg.push('\n');
    (msg, sent)
}
fn worker() {
    let mut hud = Hud::default();
    loop {
        let state = {
            let mut work = WORK.lock().unwrap_or_else(|e| e.into_inner());
            while !work.changed {
                if work.metrics.is_some() || work.progress.is_some() || work.notice.is_some() {
                    work = WAKE
                        .wait_timeout(work, Duration::from_millis(750))
                        .unwrap_or_else(|e| e.into_inner())
                        .0;
                    break;
                }
                work = WAKE.wait(work).unwrap_or_else(|e| e.into_inner());
            }
            work.changed = false;
            work.clone()
        };
        let (msg, mask) = packet(state, menu_open());
        SENT.store(if hud.send(&msg) { mask } else { 0 }, Ordering::Release);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn transmits_views_and_cycles() {
        use super::super::perf::Size;
        for (n, expected) in [Size::Off, Size::Simple, Size::Simple, Size::Full, Size::Off]
            .into_iter()
            .enumerate()
        {
            assert_eq!(Size::for_session(n as u32), expected)
        }
        let mut view = PerfView {
            fps: Some(30.),
            frame_ms: Some(33.3),
            frames_ms: vec![30.; 360],
            frame_generation: Some(larp_overlay::perf::FrameGeneration {
                backend: "DLSS".into(),
                fps: 91.,
                ratio: 3.0,
            }),
            ..Default::default()
        };
        let mini = hud_packet(2, &view);
        assert!(mini.contains("\tfps=30\tms=33.3\tfg=91"));
        assert!(!mini.contains("graph="));
        view.full = Some(Default::default());
        view.frames_ms[179] = 92.;
        let data = hud_packet(3, &view);
        let g = data
            .split("graph=")
            .nth(1)
            .unwrap()
            .split('\t')
            .next()
            .unwrap();
        assert_eq!(g.len(), 162);
        assert!(g.contains("ff"));
    }
    #[test]
    fn progress_and_warnings() {
        let p = Progress {
            made: 3,
            total: 7,
            pressure: Some(("ram", 2)),
            headline: "Checking shader cache...",
            detail: None,
            meter: false,
        };
        for mode in 0..4 {
            let start = Pending {
                metrics: Some((mode, format!("F9\t{mode}\t100"))),
                progress: Some(p),
                notice: Some("cap/30".into()),
                ..Default::default()
            };
            let (s, flags) = packet(start.clone(), false);
            assert!(
                s.contains("build=3/7\tphase=Checking shader cache...\tmeter=0\tpressure=ram/2")
            );
            assert_eq!(s.contains("notice="), mode != 3);
            assert_eq!(flags & NOTICE, NOTICE);
            assert!(!packet(start, true).0.contains("notice="));
        }
    }
}
#[derive(Default)]
struct Hud {
    child: Option<std::process::Child>,
    retry: Option<Instant>,
    embedded: bool,
}

impl Hud {
    fn send(&mut self, packet: &str) -> bool {
        use std::io::Write;
        use std::process::{Command, Stdio};
        if self
            .child
            .as_mut()
            .is_some_and(|p| !matches!(p.try_wait(), Ok(None)))
        {
            self.child = None;
            self.retry = Some(Instant::now() + Duration::from_secs(10));
        }
        if self.child.is_none() {
            if packet == "HIDE\n" || self.retry.is_some_and(|at| at > Instant::now()) {
                return false;
            }
            self.retry = Some(Instant::now() + Duration::from_secs(10));
            let Ok(exe) = std::env::current_exe() else {
                return false;
            };
            let Ok(mut child) = Command::new(exe.with_file_name("VodkaMenu.exe"))
                .arg(std::process::id().to_string())
                .arg("--perf")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
            else {
                return false;
            };
            let Some(stream) = child.stdout.take() else {
                return false;
            };
            if std::thread::Builder::new()
                .name("hud-in".into())
                .spawn(move || {
                    crate::desktop::read(std::io::BufReader::new(stream), false, |_| true)
                })
                .is_err()
            {
                return false;
            }
            self.child = Some(child);
        }
        let embedded = crate::exclusive::active();
        let [w, h] = crate::host::presentation_extent();
        if embedded != self.embedded {
            self.embedded = embedded;
            tracing::info!(embedded, w, h, "F9: changed presentation path");
        }
        let mode = if embedded {
            format!("INFRAME 1 {w} {h}\n")
        } else {
            "INFRAME 0\n".to_string()
        };
        self.child
            .as_mut()
            .and_then(|child| child.stdin.as_mut())
            .is_some_and(|pipe| {
                pipe.write_all(mode.as_bytes())
                    .and_then(|_| pipe.write_all(packet.as_bytes()))
                    .is_ok()
            })
    }
}
