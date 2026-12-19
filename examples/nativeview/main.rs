//! Test fixture for the unmodified VODKA 0.8.1 overlay renderer and runtime fitter.
//! Preview data modeled on crates/larp-overlay/examples/preview.rs and
//! crates/larp-hle/src/settings/menu/{catalog,framegen,view}.rs (GPL-3.0-or-later).
#![allow(dead_code)]
use larp_overlay::perf::{Cpu, FrameGeneration, Full, Lows, Pipelines};
use larp_overlay::settings::{Control, Info, Row, Setting};
use larp_overlay::{KeyHint, Limiter, PerfView, Picture, Pool, SettingsView, Theme, Vram};
use std::{error::Error, fs::File, io::BufWriter};
#[derive(Clone, Copy)]
enum PanelPosition {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}
#[path = "../../baseline/crates/larp-gpu/src/overlay/fit.rs"]
mod fit;
const SIZE: (u32, u32) = (2560, 1440);
const PERCENT: u32 = 100;
const OPACITY: u32 = 80;
fn png(name: &str, p: Picture, f: fit::Fit) -> Result<(), Box<dyn Error>> {
    assert!(p.width + f.x <= SIZE.0 && p.height + f.y <= SIZE.1);
    println!(
        "{name}.png {}x{} at {},{} scale={:.4}",
        p.width, p.height, f.x, f.y, f.scale
    );
    // WPF comparison PNGs are transparent. Encode native premultiplied
    // display RGB as straight RGBA with the original 8-bit alpha channel.
    let mut enc = png::Encoder::new(
        BufWriter::new(File::create(format!("{name}.png"))?),
        p.width,
        p.height,
    );
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut bytes = Vec::with_capacity(p.alpha.len() * 4);
    for (rgb, a) in p.pixels.into_iter().zip(p.alpha) {
        for c in rgb {
            bytes.push(if a == 0 {
                0
            } else {
                ((c as u32 * 255 + a as u32 / 2) / (a as u32)).min(255) as u8
            });
        }
        bytes.push(a);
    }
    enc.write_header()?.write_image_data(&bytes)?;
    Ok(())
}
fn limiter() -> Limiter {
    Limiter {
        headline: "GPU is the limit".into(),
        figure: Some("97% busy".into()),
        tip: Some("Lower the upscaling mode".into()),
        urgent: false,
    }
}
fn mb(n: u64) -> u64 {
    n << 20
}
fn vram() -> Vram {
    let pools = [
        ("Streamed", 4915),
        ("Textures", 3072),
        ("Ray tracing", 2150),
        ("Geometry", 1434),
        ("Frame gen", 819),
        ("Other", 717),
    ]
    .map(|(name, v)| Pool {
        name: name.into(),
        bytes: mb(v),
    })
    .to_vec();
    Vram {
        used: pools.iter().map(|p| p.bytes).sum(),
        target: Some(mb(13722)),
        budget: mb(15360),
        pools,
    }
}
fn performance(full: bool) -> PerfView {
    let mut frames_ms: Vec<f32> = (0..360)
        .map(|i| 33.0 + (i as f32 * 0.4).sin() * 1.7 + (i as f32 * 1.7).sin())
        .collect();
    frames_ms[91] = 62.4;
    frames_ms[234] = 52.6;
    frames_ms[251] = 58.2;
    PerfView {
        version: "0.8.1".into(),
        fps: Some(30.),
        frames_ms,
        frame_ms: Some(33.),
        frame_generation: Some(FrameGeneration {
            backend: "DLSS".into(),
            ratio: 91. / 30.,
            fps: 91.,
        }),
        render: Some(([2560, 1440], [2560, 1440])),
        lows: Some(Lows {
            one_percent_ms: 41.7,
            tenth_percent_ms: 52.6,
            longest_ms: 62.4,
        }),
        limiter: full.then(limiter),
        full: full.then(|| {
            Box::new(Full {
                gpu_percent: Some(97.),
                copied_mb: Some(41.),
                cpu: Some(Cpu {
                    own: 25.,
                    pc: 36.,
                    busiest_thread: Some(71.),
                }),
                ram: mb(28058),
                ram_total: mb(65024),
                vram: Some(vram()),
                pipelines: Pipelines {
                    ready: 117623,
                    ..Default::default()
                },
                ..Default::default()
            })
        }),
    }
}
fn setting(label: &str, control: Control, changed: bool) -> Row {
    Row::Setting(Setting {
        label: label.into(),
        control,
        tag: None,
        changed,
    })
}
fn step(l: &str, v: &str, index: usize, count: usize, changed: bool) -> Row {
    setting(
        l,
        Control::Stepper {
            value: v.into(),
            index,
            count,
        },
        changed,
    )
}
fn group(l: &str) -> Row {
    Row::Heading {
        title: l.into(),
        note: None,
        major: false,
    }
}
fn slider(l: &str, v: &str, fraction: f32) -> Row {
    setting(
        l,
        Control::Slider {
            value: v.into(),
            fraction,
        },
        false,
    )
}
fn toggle(l: &str, value: bool) -> Row {
    setting(l, Control::Switch(value), false)
}
fn hint(k: &[&str], a: &str) -> KeyHint {
    KeyHint {
        keys: k.iter().map(|s| s.to_string()).collect(),
        action: a.into(),
    }
}
fn view(selected: usize) -> SettingsView {
    let rows = vec![
        group("Image quality"),
        step("Upscaling", "DLSS", 1, 4, false),
        step("Upscaling mode", "Native", 5, 6, true),
        slider("Sharpness", "0.2", 0.2),
        step("Sharpening filter", "RCAS", 0, 3, false),
        toggle("Ray Reconstruction", false),
        group("Smoothness and response"),
        step("Frame generation", "3x", 2, 4, true),
        step("Frame generation type", "DLSS", 0, 3, false),
        step("NVIDIA Reflex", "On", 1, 3, false),
        toggle("Reflex Frame Warp", false),
        group("Detail"),
        step("Texture quality", "Full", 2, 3, false),
        slider("Draw distance", "100%", 0.8),
        slider("Pedestrian density", "100%", 0.8),
        slider("Traffic density", "100%", 0.8),
        group("Effects"),
        toggle("Motion blur", true),
        toggle("Depth of field", true),
        toggle("Vignette", true),
        toggle("Aim and speed vignette", true),
        toggle("Dark screen edges", true),
        toggle("Heat haze", true),
        toggle("Rain fix", true),
        group("Experimental"),
        toggle("Neural Rendering", false),
    ];
    let (about, applies, default) = match selected {
        1 => (
            "Rebuilds a sharp image from fewer pixels. TAAU is the game's own upscaler. DLSS needs an RTX GPU.",
            "Now, the picture resets once",
            "DLSS",
        ),
        7 => (
            "Adds frames for smoother motion. Needs DLSS, FSR or XeSS upscaling. It adds input delay, so turn it on when the game already runs at 40 FPS or more.",
            "Now",
            "Off",
        ),
        8 => (
            "DLSS works on RTX 40 and 50. On RTX 20 and 30 it needs Unlock frame generation or DLSS INT8 in the launcher. FSR and XeSS give 2x on NVIDIA and AMD GPUs. XeSS applies after a restart.",
            "Now",
            "Auto (DLSS)",
        ),
        12 => (
            "Lower this first if you run out of VRAM. Each step down halves the resolution of streamed textures.",
            "Now",
            "Full",
        ),
        _ => unreachable!(),
    };
    let Row::Setting(row) = &rows[selected] else {
        unreachable!()
    };
    let mut facts = vec![("Applies".into(), applies.into())];
    if selected == 7 || selected == 8 {
        facts.extend([
            ("Generating now".into(), "DLSS 3x".into()),
            ("Ready now".into(), "DLSS, FSR".into()),
        ]);
    }
    facts.push(("Default".into(), default.into()));
    let info = Info {
        title: row.label.clone(),
        about: about.into(),
        facts,
        notice: None,
        reset: matches!(selected, 7 | 8),
    };
    let mut view = SettingsView {
        version: "0.8.1".into(),
        tabs: [
            "Graphics",
            "Display",
            "Controls",
            "Key bindings",
            "Advanced",
        ]
        .map(str::to_string)
        .into(),
        tab: 0,
        limiter: Some(limiter()),
        fps: Some(30.),
        vram: Some(vram()),
        rows,
        selected,
        scroll: 0.,
        info,
        status: None,
        hover: None,
        hints: vec![
            hint(&["↑", "↓"], "Move"),
            hint(&["←", "→"], "Change"),
            hint(&["Tab"], "Next tab"),
            hint(&["F10"], "Hide"),
        ],
    };
    view.scroll = view.scroll_to(selected);
    view
}
fn main() -> Result<(), Box<dyn Error>> {
    let theme = Theme::parse("ember").for_opacity(OPACITY);
    for (name, full) in [("native-f9-compact", false), ("native-f9-full", true)] {
        let hud = performance(full);
        let f = fit::corner(SIZE, hud.size(), PERCENT, PanelPosition::TopLeft).unwrap();
        png(name, hud.draw_with_opacity(&theme, f.scale, OPACITY), f)?;
    }
    let f = fit::settings(SIZE, PERCENT).unwrap();
    for (name, index) in [
        ("native-f10-graphics", 1),
        ("native-f10-fg", 7),
        ("native-f10-generator", 8),
        ("native-f10-detail", 12),
    ] {
        png(
            name,
            view(index).draw_with_opacity(&theme, f.scale, OPACITY),
            f,
        )?;
    }
    Ok(())
}
