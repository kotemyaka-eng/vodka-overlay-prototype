use super::{companion::Pipe, rows::Row, *};
use std::fs;
use std::path::PathBuf;

pub(super) fn folder() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("VodkaPC-Continued"))
}
fn position() -> Option<PathBuf> {
    Some(folder()?.join("native-f9-position.txt"))
}
fn display(mode: u8, bottom: bool) -> u8 {
    match mode {
        1 => {
            if bottom {
                2
            } else {
                1
            }
        }
        2 => 3,
        _ => 0,
    }
}
fn underlying(mode: u8) -> u8 {
    match mode {
        1 | 2 => 1,
        3 => 2,
        _ => 0,
    }
}
fn action(nav: Do) -> u8 {
    match nav {
        Do::Up => 1,
        Do::Down => 2,
        Do::Left => 4,
        Do::Right => 8,
        Do::Enter => 16,
        Do::Back => 32,
        Do::LeafBefore => 64,
        Do::LeafAfter => 128,
        Do::Reset => 0,
    }
}

#[derive(Default)]
pub(super) struct Desktop {
    pub menu: Option<Pipe>,
    pub hud: Option<Pipe>,
    pub bottom: bool,
    pub(super) rows: Vec<Row>,
    typing: bool,
    waiting: Option<&'static str>,
    pub shown: bool,
    next_status: Option<Instant>,
    status: String,
    failed: [bool; 2],
    pub mode: u8,
}
impl Desktop {
    pub fn init(&mut self) {
        self.bottom = position().and_then(|path| fs::read_to_string(path).ok()).as_deref() == Some("bottom");
    }
    pub fn ready(&mut self, show: bool, figures: u8) -> bool {
        let mut changed = false;
        for (i, p) in [&mut self.menu, &mut self.hud].into_iter().enumerate() {
            if self.failed[i] {
                continue;
            }
            let needed = if i == 0 { show } else { figures != 0 };
            if p.is_none() && needed {
                match Pipe::spawn(i == 1) {
                    Ok(pipe) => {
                        *p = Some(pipe);
                        tracing::info!("Native: VodkaMenu channel {i} ready");
                    }
                    Err(e) => {
                        self.failed[i] = true;
                        tracing::warn!("Native: using built-in panel {i}: {e}");
                    }
                }
            }
            if p.as_ref()
                .is_some_and(|c| !c.healthy(i == 1 || pointer::foreground().is_some()))
            {
                *p = None;
                self.failed[i] = true;
                changed = true;
                tracing::warn!("Native: lost VodkaMenu channel {i}, restoring built-in panel");
                if i == 0 {
                    self.waiting = None;
                    self.typing = false;
                    mnk::set_capturing_rebind(false);
                }
            }
            if !needed && let Some(pipe) = p {
                pipe.hide()
            }
        }
        changed
    }
    pub fn display(&self) -> u8 {
        display(FIGURES.load(Relaxed), self.bottom)
    }
    pub fn change_mode(&mut self, next: u8) -> Result<(), String> {
        let target = underlying(next);
        if target != FIGURES.load(Relaxed) {
            settings::cycle_overlay_to(target)?;
        }
        self.bottom = next == 2;
        if profiles::autosave(&["perf_overlay"], false).is_err() {
            self.send("SYNC_ERROR".into());
        }
        if matches!(next, 1 | 2)
            && let Some(path) = position()
        {
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir).map_err(|e| e.to_string())?;
            }
            fs::write(path, if self.bottom { "bottom" } else { "top" }).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
    pub fn send(&self, msg: String) {
        if let Some(pipe) = &self.menu {
            pipe.send(msg)
        }
    }
    pub fn sync(&mut self, menu: &Menu) {
        let msg = rows::snapshot(&menu.leaves, self.display(), &mut self.rows);
        if let Some(pipe) = &mut self.menu {
            pipe.send(profiles::list());
            pipe.show(msg)
        }
    }
    pub fn telemetry(&mut self, now: Instant, view: advisor::View) {
        if self.menu.is_none() || !self.shown || self.next_status.is_some_and(|t| t > now) {
            return;
        }
        self.next_status = Some(now + Duration::from_millis(500));
        let nr = render::nr::status().replace(['\n', '\t', '\r'], " ");
        let mut status = format!("NR\t{nr}");
        if let Some(state) = render::framegen::generation() {
            let run = state
                .live
                .running
                .map(|(b, n)| format!("{} {n}×", b.name()))
                .unwrap_or_default();
            let ready = state.live.ready().map(|b| b.name()).collect::<Vec<_>>().join(", ");
            let auto = state.live.auto.map(|b| b.name()).unwrap_or_default();
            status.push_str(&format!("\nFG\t{run}\t{ready}\t{auto}\t\t\t\t"));
        }
        let usage = load::vram()
            .map(|v| {
                format!(
                    "{:.1}/{:.1}",
                    v.used as f64 / 1073741824.,
                    v.target.unwrap_or(v.budget) as f64 / 1073741824.
                )
            })
            .unwrap_or_default();
        let data = larp_overlay::PerfView {
            limiter: view.menu_limiter(),
            ..Default::default()
        };
        status.push_str(&format!("\nADVISOR\t{usage}\t{}", rows::diagnosis(&data)));
        if status != self.status {
            self.send(status.clone());
            self.status = status;
        }
    }
    pub fn hide(&mut self) {
        self.shown = false;
        self.next_status = None;
        self.status.clear();
        self.typing = false;
        self.waiting = None;
        mnk::set_capturing_rebind(false);
        if let Some(p) = &mut self.menu {
            p.hide();
        }
    }
    pub fn cancel_capture(&mut self) {
        if self.waiting.take().is_some() {
            mnk::set_capturing_rebind(false);
        }
    }
    fn capture(&mut self, key: u8) -> Result<bool, String> {
        let Some(name) = self.waiting.take() else { return Ok(false) };
        mnk::set_capturing_rebind(false);
        if key == 0x1b {
            return Ok(true);
        }
        if name == "menu_key" {
            if key == mnk::panel_key() {
                return Err("Клавиша уже открывает F9.".into());
            }
            mnk::check_shortcut(key).map_err(|e| e.to_string())?;
            let at = larp_game::settings::SETTINGS
                .iter()
                .find(|d| d.key == name)
                .and_then(|d| d.choices.iter().position(|v| v.value == f64::from(key)))
                .ok_or("Недоступная клавиша меню.")?;
            settings::choose(name, Some(at))?;
        } else {
            controls::bind(name, (key != 0x2e).then_some(key))?
        }
        if profiles::autosave(&[name], name != "menu_key").is_err() {
            self.send("SYNC_ERROR".into());
        }
        Ok(true)
    }
    fn reset(&mut self, page: u8) -> Result<bool, String> {
        if page == 10 {
            settings::controller::reset(false)?;
            return Ok(true);
        }
        if page > 6 {
            return Ok(false);
        }
        for row in &self.rows {
            if row.page != page
                || row.kind == "fixed"
                || row.pad.is_some()
                || row.key.starts_with("controller_")
                || row.key.starts_with("left_stick_")
                || row.key.starts_with("right_stick_")
            {
                continue;
            }
            if let Some(id) = row.control {
                controls::reset(id)?
            } else if row.key == "WalkScale" {
                continue;
            } else {
                settings::choose(row.key, None)?
            }
        }
        let keys = self.rows.iter().filter(|r| r.page == page).map(|r| r.key).collect::<Vec<_>>();
        if profiles::autosave(&keys, page == 5).is_err() {
            self.send("SYNC_ERROR".into());
        }
        Ok(true)
    }
    pub(super) fn command(&mut self, line: &str) -> Result<bool, String> {
        match line {
            "CLOSE" => {
                OPEN.store(false, Relaxed);
                return Ok(false);
            }
            "NAMING 1" | "NAMING 0" => {
                self.typing = line.ends_with('1');
                return Ok(false);
            }
            "KEY" => {
                self.waiting = Some("menu_key");
                mnk::set_capturing_rebind(true);
                return Ok(false);
            }
            "DEFAULTKEY" => {
                settings::choose("menu_key", None)?;
                if profiles::autosave(&["menu_key"], false).is_err() {
                    self.send("SYNC_ERROR".into());
                }
                return Ok(true);
            }
            _ => {}
        }
        if let Some(s) = line.strip_prefix("MOUSE ") {
            if let Ok(vk @ (1 | 2 | 4 | 5 | 6)) = s.parse() {
                return self.capture(vk);
            }
        }
        if let Some(s) = line.strip_prefix("RESET ")
            && let Ok(page) = s.parse()
        {
            return self.reset(page);
        }
        if let Some(req) = line.strip_prefix("PRESET\t") {
            match profiles::request(req) {
                Ok(()) => {
                    self.send("SAVED\tПрофиль обновлён".into());
                    return Ok(true);
                }
                Err(e) => {
                    self.send(format!("PRESET_ERROR\t{}", e.replace(['\r', '\n', '\t'], " ")));
                    return Ok(false);
                }
            }
        }
        let mut fields = line.split_whitespace();
        if fields.next() != Some("SET") {
            return Ok(false);
        }
        let Some(id) = fields.next() else { return Ok(false) };
        let Some(to) = fields.next().and_then(|s| s.parse::<usize>().ok()) else {
            return Ok(false);
        };
        let Some(row) = self
            .rows
            .iter()
            .find(|r| r.id == id && r.kind != "fixed" && r.codes.contains(&to))
        else {
            return Ok(true);
        };
        let key = row.key;
        let binds = row.control.is_some() || key == "WalkScale";
        if row.kind == "bind" {
            self.waiting = Some(row.key);
            mnk::set_capturing_rebind(true);
            return Ok(false);
        }
        if let Some((seat, button)) = row.pad {
            if to < 16 {
                settings::controller::bind(seat, button, to)?
            }
        } else if row.key == "perf_overlay" {
            self.change_mode(to as u8)?
        } else if controls::has(row.key) {
            controls::set(row.key, to)?
        } else if to != 255 {
            settings::choose(row.key, to.checked_sub(1))?
        }
        if key != "perf_overlay" && profiles::autosave(&[key], binds).is_err() {
            self.send("SYNC_ERROR".into());
        }
        Ok(true)
    }
    pub fn input(&mut self, event: &Option<Event>, nav: Option<Do>) -> Result<bool, String> {
        if let Some(Event::Command(line)) = event {
            return self.command(line);
        }
        if let Some(Event::Key { vk, again, shift }) = *event {
            if self.waiting.is_some() {
                return if again { Ok(false) } else { self.capture(vk) };
            }
            // SAFETY: sample only key state while this game's menu has focus.
            let ctrl = unsafe { windows_sys::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState(17) } < 0;
            if ctrl && vk == 0x46 {
                self.send("FIND".into());
                return Ok(false);
            }
            if self.typing && !matches!(vk, 0x1b | 0x0d | 0x26 | 0x28 | 0x09) {
                self.send(format!("TYPE\t{vk}\t{}", u8::from(shift)));
                return Ok(false);
            }
            if let Some(what) = wanted(vk, again, shift) {
                self.send(format!("INPUT\t{}\t0", action(what)))
            }
        }
        if let Some(what) = nav {
            if self.waiting.is_some() {
                return self.capture(0x1b);
            }
            self.send(format!("INPUT\t{}\t1", action(what)));
        }
        if let Some(p) = pointer::take()
            && p.wheel != 0
        {
            self.send(format!("WHEEL\t{}", p.wheel.saturating_mul(-120)))
        }
        Ok(false)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_positions_survive_three_setting_values() {
        for n in 0..4 {
            assert_eq!(display(underlying(n), n == 2), n)
        }
        assert_eq!([0, 1, 2, 3].map(underlying), [0, 1, 1, 2]);
    }
    #[test]
    fn navigation_bits_match_shared_menu() {
        assert_eq!(
            [
                Do::Up,
                Do::Down,
                Do::Left,
                Do::Right,
                Do::Enter,
                Do::Back,
                Do::LeafBefore,
                Do::LeafAfter
            ]
            .map(action),
            [1, 2, 4, 8, 16, 32, 64, 128]
        );
    }
}
