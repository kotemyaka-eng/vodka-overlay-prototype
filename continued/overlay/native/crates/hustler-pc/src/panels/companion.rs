//! Communicate with the same windowless WPF panels as Legacy.
//! No blocking writes or process waits on the game or panel thread.
use super::{Arc, Event, Mutex, Pane, lock, tell};
use std::io::{self, BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering::*};
use std::sync::mpsc::{SyncSender, sync_channel};
use std::time::{Duration, Instant};

struct Frame {
    size: [u32; 2],
    pane: Arc<Pane>,
}

fn read_frame(line: &str, input: &mut impl io::Read, picture: [u32; 2]) -> io::Result<Frame> {
    let fail = || io::Error::other("invalid desktop image");
    let v = line
        .split_ascii_whitespace()
        .map(str::parse::<u32>)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| fail())?;
    let [w, h, x, y, dw, dh, cw, ch] = v[..] else {
        return Err(fail());
    };
    if w == 0
        || h == 0
        || w > 1050
        || h > 1024
        || w * h > 1024 * 1024
        || dw == 0
        || dh == 0
        || cw > 32768
        || ch > 32768
        || x.saturating_add(dw) > cw
        || y.saturating_add(dh) > ch
        || dw > 4096
        || dh > 4096
        || dw * dh > 4 * 1024 * 1024
    {
        return Err(fail());
    }
    // Window client pixels and swapchain pixels may differ (DPI, window resize or render scaling).
    let [pw, ph] = if picture.contains(&0) { [cw, ch] } else { picture };
    let axis = |v: u32, from: u32, to: u32| ((u64::from(v) * u64::from(to) + u64::from(from) / 2) / u64::from(from)) as u32;
    let (left, top) = (axis(x, cw, pw), axis(y, ch, ph));
    let (dw, dh) = (axis(x + dw, cw, pw) - left, axis(y + dh, ch, ph) - top);
    if dw == 0 || dh == 0 || dw > 4096 || dh > 4096 || dw * dh > 4 * 1024 * 1024 {
        return Err(fail());
    }
    let mut bytes = vec![0u8; (w * h * 4) as usize];
    input.read_exact(&mut bytes)?;
    let mut texels = Vec::with_capacity((dw * dh) as usize);
    for j in 0..dh {
        let start = (((2 * j + 1) * h / (2 * dh)) * w * 4) as usize;
        let row = &bytes[start..start + (w * 4) as usize];
        if w == dw {
            texels.extend(row.chunks_exact(4).map(|p| u32::from_le_bytes(p.try_into().unwrap())));
        } else {
            for i in 0..dw {
                let b = ((2 * i + 1) * w / (2 * dw) * 4) as usize;
                texels.push(u32::from_le_bytes(row[b..b + 4].try_into().unwrap()));
            }
        }
    }
    Ok(Frame {
        size: [pw, ph],
        pane: Arc::new(Pane {
            at: [left, top],
            size: [dw, dh],
            texels,
        }),
    })
}

#[derive(Default)]
struct Slot {
    frame: Option<Frame>,
    skip: usize,
    sent: Option<Instant>,
    dirty: bool,
}
pub(super) struct Pipe {
    writer: SyncSender<String>,
    slot: Arc<Mutex<Slot>>,
    alive: Arc<AtomicBool>,
    visible: bool,
}
impl Pipe {
    pub fn spawn(hud: bool) -> io::Result<Self> {
        let exe = std::env::current_exe()?;
        let root = exe.parent().ok_or_else(|| io::Error::other("no Native path"))?;
        let exe = if root.file_name().is_some_and(|s| s.eq_ignore_ascii_case("native")) {
            root.parent().unwrap_or(root)
        } else {
            root
        }
        .join("VodkaMenu.exe");
        let mut cmd = Command::new(exe);
        cmd.arg(std::process::id().to_string());
        if hud {
            cmd.arg("--perf");
        }
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let mut input = child.stdin.take().unwrap();
        let mut out = BufReader::new(child.stdout.take().unwrap());
        let (writer, rx) = sync_channel::<String>(64);
        let alive = Arc::new(AtomicBool::new(true));
        let running = alive.clone();
        let slot = Arc::new(Mutex::new(Slot::default()));
        let target = slot.clone();
        std::thread::Builder::new().name("native-ui-send".into()).spawn(move || {
            for msg in rx {
                if writeln!(input, "{msg}").is_err() {
                    break;
                }
            }
        })?;
        std::thread::Builder::new().name("native-ui-read".into()).spawn(move || {
            loop {
                let mut line = String::new();
                if !matches!(out.read_line(&mut line),Ok(n) if n>0 && n<=8192) {
                    break;
                }
                let msg = line.trim_end_matches(['\r', '\n']);
                if let Some(header) = msg.strip_prefix("PIXELS ") {
                    let packed = super::PICTURE.load(Acquire);
                    let Ok(frame) = read_frame(header, &mut out, [(packed >> 32) as u32, packed as u32]) else {
                        break;
                    };
                    let mut s = lock(&target);
                    if s.skip > 0 {
                        continue;
                    }
                    s.frame = Some(frame);
                    s.sent = None;
                    if !s.dirty {
                        s.dirty = true;
                        tell(Event::Desktop);
                    }
                } else if msg == "CLEAR" {
                    let mut s = lock(&target);
                    s.skip = s.skip.saturating_sub(1);
                    s.frame = None;
                } else if !hud && lock(&target).skip == 0 {
                    tell(Event::Command(line.trim_end_matches(['\r', '\n']).to_owned()));
                }
            }
            running.store(false, Release);
            tell(Event::Desktop);
            drop(out);
            let _ = child.wait();
        })?;
        let result = Self {
            writer,
            slot,
            alive,
            visible: false,
        };
        result.send("INFRAME 1".into());
        Ok(result)
    }
    pub fn send(&self, msg: String) {
        if self.writer.try_send(msg).is_err() {
            self.alive.store(false, Release);
            tell(Event::Desktop);
        }
    }
    pub fn show(&mut self, packet: String) {
        let first = !self.visible;
        self.visible = true;
        lock(&self.slot).sent.get_or_insert_with(Instant::now);
        self.send(packet);
        if first {
            self.send("SHOW".into())
        }
    }
    pub fn hud(&mut self, packet: String) {
        self.visible = true;
        lock(&self.slot).sent.get_or_insert_with(Instant::now);
        self.send(packet);
    }
    pub fn hide(&mut self) {
        if self.visible {
            self.visible = false;
            {
                let mut s = lock(&self.slot);
                s.frame = None;
                s.sent = None;
                s.skip += 1;
            }
            self.send("HIDE".into());
        }
    }
    pub fn frame(&self, size: [u32; 2]) -> Option<Arc<Pane>> {
        let mut s = lock(&self.slot);
        s.dirty = false;
        let f = s.frame.as_ref()?;
        (self.visible && f.size == size).then(|| f.pane.clone())
    }
    pub fn healthy(&self, foreground: bool) -> bool {
        if !self.alive.load(Acquire) {
            return false;
        }
        let mut s = lock(&self.slot);
        if !foreground && s.sent.is_some() {
            s.sent = Some(Instant::now())
        }
        !s.sent.is_some_and(|start| start.elapsed() > Duration::from_secs(8))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn desktop_pixels_are_premultiplied_and_stay_inside_the_frame() {
        let mut data = &[1, 2, 3, 4, 5, 6, 7, 8][..];
        let f = read_frame("2 1 4 5 4 2 8 7", &mut data, [8, 7]).unwrap();
        assert_eq!(f.pane.at, [4, 5]);
        let scaled = read_frame("1 1 4 5 2 1 8 7", &mut &[0; 4][..], [16, 14]).unwrap();
        assert_eq!((scaled.pane.at, scaled.pane.size), ([8, 10], [4, 2]));
        assert_eq!(f.pane.texels, [0x04030201, 0x04030201, 0x08070605, 0x08070605].repeat(2));
        for h in [
            "0 1 4 5 4 2 8 7",
            "2 1 4 5 5 2 8 7",
            "2 1 4 5 4 2 8 7",
            "1 1 0 0 16384 16384 16384 16384",
            "x",
        ] {
            assert!(read_frame(h, &mut data, [8, 7]).is_err());
        }
    }
}

#[test]
#[ignore = "Requires the bundled WPF executable and a private test directory"]
fn real_hud_pipe() {
    let mut pipe = Pipe::spawn(true).unwrap();
    for mode in [1, 2, 3] {
        pipe.hud(super::rows::hud(
            mode,
            100,
            [2560, 1440],
            &larp_overlay::PerfView {
                fps: Some(33.),
                frame_ms: Some(30.2),
                ..Default::default()
            },
        ));
        let deadline = Instant::now() + Duration::from_secs(8);
        let frame = loop {
            if let Some(frame) = pipe.frame([2560, 1440]) {
                break frame;
            }
            assert!(Instant::now() < deadline, "no WPF image in mode {mode}");
            std::thread::sleep(Duration::from_millis(12));
        };
        assert!(frame.texels.iter().any(|v| *v != 0));
        match mode {
            1 => assert!(frame.at[1] < 15 && frame.at[0] > 900),
            2 => assert!(frame.at[1] > 1380 && frame.at[0] > 900),
            _ => assert!(frame.at[0] > 2100 && frame.size[1] > 250),
        }
        pipe.hide();
        assert!(pipe.frame([2560, 1440]).is_none());
    }
}
