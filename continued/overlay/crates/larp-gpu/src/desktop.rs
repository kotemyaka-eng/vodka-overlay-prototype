//! Small, bounded UI surfaces from the bundled helper. The helper supplies
//! premultiplied BGRA, the same alpha convention as the existing HUD.
use crate::host::Host;
use crate::overlay::DesktopSurface as Surface;
use std::io::{self, BufRead};
use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

pub(crate) struct Image {
    pub w: u32,
    pub h: u32,
    pub rect: [u32; 4],
    pub client: [u32; 2],
    pub pixels: Vec<u8>,
}
#[derive(Default)]
struct Layer {
    pending: Option<Image>,
    cached: Option<Surface>,
    received: Option<std::time::Instant>,
}
static LAYERS: [Mutex<Layer>; 2] = [const {
    Mutex::new(Layer {
        pending: None,
        cached: None,
        received: None,
    })
}; 2];
fn fresh(at: Option<std::time::Instant>) -> bool {
    at.is_some_and(|t| t.elapsed() < std::time::Duration::from_secs(2))
}
#[test]
fn embedded_hud_requires_current_pixels_for_native_fallback() {
    let now = std::time::Instant::now();
    assert!(!fresh(None));
    assert!(fresh(Some(now)));
    assert!(!fresh(Some(now - std::time::Duration::from_secs(3))));
}
static VISIBLE: [AtomicBool; 2] = [const { AtomicBool::new(false) }; 2];
static MENU_DRAWN: AtomicBool = AtomicBool::new(false);
pub fn drawn() -> bool {
    MENU_DRAWN.load(Ordering::Acquire)
}
pub fn clear(menu: bool) {
    let i = menu as usize;
    let mut layer = LAYERS[i].lock().unwrap_or_else(|e| e.into_inner());
    *layer = Layer::default();
    VISIBLE[i].store(false, Ordering::Release);
    if menu {
        MENU_DRAWN.store(false, Ordering::Release);
    }
}
pub(crate) fn clear_all() {
    clear(true);
    clear(false)
}
pub(crate) fn shown() -> bool {
    crate::exclusive::active() && VISIBLE.iter().any(|v| v.load(Ordering::Acquire))
}

pub fn read(mut input: impl BufRead, menu: bool, mut command: impl FnMut(String) -> bool) {
    let result = read_stream(&mut input, menu, &mut command);
    clear(menu);
    if let Err(e) = result {
        tracing::warn!(%e,"F9/F10 surface stream stopped");
    }
}
fn read_stream(
    input: &mut impl BufRead,
    menu: bool,
    command: &mut impl FnMut(String) -> bool,
) -> io::Result<()> {
    let i = menu as usize;
    loop {
        let mut line = String::new();
        if input.read_line(&mut line)? == 0 {
            return Ok(());
        }
        let line = line.trim_end_matches(['\n', '\r']);
        if line == "CLEAR" {
            clear(menu);
            continue;
        }
        let Some(args) = line.strip_prefix("PIXELS ") else {
            if !command(line.to_owned()) {
                return Ok(());
            }
            continue;
        };
        let image = decode(args, input)?;
        if crate::exclusive::active() {
            let mut slot = LAYERS[i].lock().unwrap_or_else(|e| e.into_inner());
            if !menu && slot.received.is_none() {
                tracing::info!(rect=?image.rect,client=?image.client,"F9: first in-frame image received");
            }
            slot.received = Some(std::time::Instant::now());
            slot.pending = Some(image);
            VISIBLE[i].store(true, Ordering::Release);
        }
    }
}
fn decode(line: &str, input: &mut impl io::Read) -> io::Result<Image> {
    let values = line
        .split_ascii_whitespace()
        .map(str::parse::<u32>)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| io::Error::other("invalid UI dimensions"))?;
    let [w, h, x, y, dw, dh, cw, ch] = values[..] else {
        return Err(io::Error::other("invalid UI header"));
    };
    // Keep the 4 MiB allocation bound for the wider 1050-pixel F10 panel.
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
    {
        return Err(io::Error::other("invalid UI bounds"));
    }
    let mut pixels = vec![0u8; (w * h * 4) as usize];
    input.read_exact(&mut pixels)?;
    Ok(Image {
        w,
        h,
        rect: [x, y, dw, dh],
        client: [cw, ch],
        pixels,
    })
}
pub(crate) fn surface(host: &Host, menu: bool, size: (u32, u32)) -> Option<Surface> {
    let i = menu as usize;
    if !shown() || !VISIBLE[i].load(Ordering::Acquire) {
        return None;
    }
    let mut slot = LAYERS[i].lock().unwrap_or_else(|e| e.into_inner());
    if !menu && !fresh(slot.received) {
        return None;
    }
    if let Some(img) = slot.pending.take() {
        slot.cached = crate::overlay::desktop_surface(host, &img, size, slot.cached.as_ref());
        if slot.cached.is_none() && menu {
            crate::exclusive::abort();
        }
    }
    slot.cached.as_ref().filter(|s| s.size == size).cloned()
}
pub(crate) fn presented() {
    if VISIBLE[1].load(Ordering::Acquire) {
        MENU_DRAWN.store(true, Ordering::Release)
    }
}
#[test]
fn desktop_wide_settings_panel_with_and_without_descriptions() {
    for height in [652, 758] {
        let header = format!("1050 {height} 12 12 1055 {height} 2560 1440");
        let image = decode(&header, &mut io::repeat(0)).unwrap();
        assert_eq!(image.pixels.len(), 1050 * height * 4);
    }
    for header in [
        "1051 758 12 12 1055 758 2560 1440",
        "1050 1024 0 0 1050 1024 2560 1440",
    ] {
        assert!(decode(header, &mut io::repeat(0)).is_err());
    }
}
#[test]
fn desktop_validates_extents_and_keeps_command_boundaries() {
    let mut input = io::Cursor::new(b"PIXELS 1 1 0 0 1 1 1280 720\n\r\n\0\xffNEXT\n");
    let mut out = Vec::new();
    read_stream(&mut input, false, &mut |s| {
        out.push(s);
        true
    })
    .unwrap();
    assert_eq!(out, ["NEXT"]);
    for bad in [
        "0 1 0 0 1 1 1 1",
        "3000 1000 0 0 1 1 1 1",
        "1 1 1 1 10 1 2 2",
        "1 1 0 0 1 1 1 1",
    ] {
        assert!(decode(bad, &mut io::empty()).is_err());
    }
}
