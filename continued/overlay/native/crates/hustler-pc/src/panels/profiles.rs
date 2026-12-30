//! Share VPC1 records with the launcher, keeping settings it owns unchanged.
use super::settings::{self, read as read_settings, write as save};
use hustler_input::mnk;
use std::fmt::Write as _;
use std::io::{self, Error};
use std::path::{Path, PathBuf};
const SPLIT: &str = "\n[bindings]\n";
fn home() -> io::Result<PathBuf> {
    Ok(super::desktop::folder()
        .ok_or_else(|| Error::other("No profile directory"))?
        .join("presets"))
}
fn location(folder: &Path, name: &str) -> io::Result<PathBuf> {
    if name.is_empty() || name.trim() != name || name.chars().count() > 40 || name.chars().any(char::is_control) {
        return Err(Error::other("Название профиля должно содержать от 1 до 40 символов"));
    }
    // Keep the original naming and validation rules in the standalone menu.
    if !linked() && (name.chars().count() > 24 || !name.chars().all(|c| c.is_alphanumeric() || " _-().+".contains(c))) {
        return Err(Error::other("Название до 24 символов. Используй буквы, цифры и пробелы."));
    }
    let lower = name.to_lowercase();
    let stem = if name.chars().all(|c| c.is_alphanumeric() || " _-().+".contains(c)) {
        lower
    } else {
        if lower.len() > 120 {
            return Err(Error::other("Слишком длинное имя профиля"));
        }
        let mut encoded = String::from("~");
        for byte in lower.bytes() {
            let _ = write!(encoded, "{byte:02x}");
        }
        encoded
    };
    Ok(folder.join(format!("p-{stem}.vpc")))
}

// Keep desktop profiles and runner files separate from the stock launch path.
// Only the patched launcher may opt its child process into the shared protocol.
pub(super) fn linked() -> bool {
    static LINK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *LINK.get_or_init(|| {
        std::env::var("VODKA_PROFILE_SYNC").as_deref() == Ok("1")
            && home().is_ok_and(|dir| dir.parent().is_some_and(|p| p.join("sync-v1.enabled").is_file()))
    })
}

fn notify(folder: &Path, action: &str, name: &str) -> io::Result<()> {
    let dir = folder.parent().ok_or_else(|| Error::other("Нет папки профилей"))?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(Error::other)?
        .as_nanos()
        .to_string();
    let request = dir.join("sync-request.txt");
    if action == "DELETE" {
        save(&dir.join(format!("sync-delete-{stamp}.txt")), None, name)?;
    }
    save(
        &request,
        read_settings(&request)?.as_deref(),
        &format!("{stamp}\t{action}\t{name}"),
    )
}

fn names(folder: &Path) -> Vec<String> {
    let mut list = Vec::new();
    if let Ok(files) = std::fs::read_dir(folder) {
        for entry in files.flatten() {
            let path = entry.path();
            if path.extension().and_then(|s| s.to_str()) != Some("vpc") {
                continue;
            }
            if let Ok(Some(text)) = read_settings(&path)
                && let Some(title) = text.lines().next().and_then(|l| l.strip_prefix("VPC1 "))
                && location(folder, title).as_ref().ok() == Some(&path)
            {
                list.push(title.to_string());
            }
        }
    }
    list.sort_by_key(|name| name.to_lowercase());
    list
}
pub(super) fn list() -> String {
    let Ok(folder) = home() else { return "PRESETS\t".to_owned() };
    let selected = read_settings(&folder.join("selected.txt")).ok().flatten().unwrap_or_default();
    let names = names(&folder);
    let active = if names.contains(&selected) { &selected } else { "" };
    format!("PRESETS\t{active}\t{}", names.join("\t"))
}

fn active() -> io::Result<(PathBuf, String)> {
    if !linked() {
        return Err(Error::other("Профили доступны при запуске через лаунчер Continued."));
    }
    let dir = home()?;
    Ok((dir.clone(), read_settings(&dir.join("selected.txt"))?.unwrap_or_default()))
}
fn document(name: &str, raw: &str) -> io::Result<(String, String)> {
    let text = raw.replace("\r\n", "\n");
    let (a, b) = text.split_once(SPLIT).ok_or_else(|| Error::other("Файл профиля повреждён"))?;
    if a.lines().next() != Some(format!("VPC1 {name}").as_str())
        || !a
            .lines()
            .nth(1)
            .is_some_and(|s| s.strip_prefix("menu_key=").is_some_and(|v| v.parse::<u8>().is_ok()))
    {
        return Err(Error::other("Проверь имя и клавишу меню в профиле"));
    }
    Ok((a.into(), b.into()))
}
fn text_for(o: &settings::Shown) -> String {
    o.custom
        .as_ref()
        .map(|(s, _)| s.clone())
        .or_else(|| o.pick.and_then(|i| o.def.choices.get(i)).map(|v| v.text.into()))
        .unwrap_or_else(|| "default".into())
}
fn snapshot(name: &str, base: Option<&str>, changed: &[&str], keys: bool) -> io::Result<String> {
    let (head, mut bindings) = match base {
        Some(raw) => document(name, raw)?,
        None => (String::new(), String::new()),
    };
    let mut out = format!("VPC1 {name}\nmenu_key={}", mnk::menu_key());
    let shown = settings::shown();
    let mut seen = std::collections::HashSet::new();
    for line in head.lines().skip(2) {
        out.push('\n');
        if let Some((key, _)) = line.split_once('=') {
            seen.insert(key);
            if changed.contains(&key)
                && let Some(o) = shown.iter().find(|o| o.def.key == key && o.fixed.is_none())
            {
                let _ = write!(out, "{key}={}", text_for(o));
                continue;
            }
        }
        out.push_str(line)
    }
    for o in &shown {
        let key = o.def.key;
        if !seen.contains(key)
            && o.fixed.is_none()
            && (changed.contains(&key) || base.is_none())
            && !matches!(key, "resolution" | "game_dir" | "cache_dir")
        {
            let _ = write!(out, "\n{key}={}", text_for(o));
        }
    }
    if keys
        && let Some(path) = mnk::bindings_path()
        && let Some(s) = read_settings(&path)?
    {
        bindings = portable(&s);
    }
    Ok(format!("{out}{SPLIT}{bindings}"))
}
fn enabled(line: &str) -> bool {
    line.split_once('=')
        .is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case("Enabled"))
}
fn portable(text: &str) -> String {
    text.trim_start_matches('\u{feff}')
        .split_inclusive('\n')
        .filter(|l| !enabled(l))
        .collect()
}
pub(super) fn autosave(fields: &[&str], bindings: bool) -> io::Result<()> {
    if !linked() {
        return Ok(());
    }
    let (dir, name) = active()?;
    if name.trim().is_empty() || name.trim() == "Default" {
        return Ok(());
    }
    let path = location(&dir, name.trim())?;
    let old = read_settings(&path)?.ok_or_else(|| Error::other("Активный профиль отсутствует"))?;
    let next = snapshot(name.trim(), Some(&old), fields, bindings)?;
    if next != old {
        if active()?.1 != name {
            return Err(Error::other("Профиль изменён в лаунчере"));
        }
        save(&path, Some(&old), &next)?;
        notify(&dir, "SAVE", name.trim())?;
    }
    Ok(())
}
fn load(folder: &Path, prior: &str, name: &str, raw: &str) -> Result<(), String> {
    let (head, keys) = document(name, raw).map_err(|e| e.to_string())?;
    let options = settings::shown();
    let mut changes = Vec::new();
    let saved: std::collections::HashMap<_, _> = head.lines().skip(2).filter_map(|s| s.split_once('=')).collect();
    for o in &options {
        let k = o.def.key;
        let Some(v) = saved.get(k) else { continue };
        if o.fixed.is_some() || o.custom.is_some() || matches!(k, "resolution" | "renderer") || text_for(o) == *v {
            continue;
        }
        let Ok(next) = settings::named(k, v) else { continue };
        if o.pick != next {
            changes.push((k, o.pick, next))
        }
    }
    let oldkeys = mnk::bindings_path()
        .map(|path| read_settings(&path))
        .transpose()
        .map_err(|e| e.to_string())?
        .flatten();
    let mut applied = Vec::new();
    let mut replaced = None;
    let result = (|| -> Result<(), String> {
        for (k, old, next) in changes {
            applied.push((k, old));
            settings::choose(k, next)?;
        }
        if let Some(old) = &oldkeys
            && !keys.trim().is_empty()
            && portable(old) != portable(&keys)
        {
            let mut next = portable(&keys);
            for line in old.lines().filter(|l| enabled(l)) {
                let _ = write!(next, "\n{line}\n");
            }
            mnk::replace_profile(old, &next)?;
            replaced = Some(next);
        }
        save(&folder.join("selected.txt"), Some(prior), name).map_err(|e| e.to_string())
    })();
    if let Err(e) = result {
        if let (Some(next), Some(old)) = (replaced, oldkeys) {
            let _ = mnk::replace_profile(&next, &old);
        }
        for (k, old) in applied.into_iter().rev() {
            let _ = settings::choose(k, old);
        }
        return Err(e);
    }
    Ok(())
}
pub(super) fn request(req: &str) -> Result<(), String> {
    let (act, name) = req.split_once('\t').ok_or("Недопустимый запрос")?;
    let (dir, old) = active().map_err(|e| e.to_string())?;
    let path = location(&dir, name).map_err(|e| e.to_string())?;
    let read = |path: &Path| {
        read_settings(path)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "Профиль отсутствует".to_string())
    };
    if name.eq_ignore_ascii_case("Default") {
        return Err("Системный профиль".into());
    }
    match act {
        "NEW" => {
            let base = location(&dir, old.trim()).ok().and_then(|p| read(&p).ok());
            let renamed = base.map(|s| s.replacen(&format!("VPC1 {}", old.trim()), &format!("VPC1 {name}"), 1));
            let fields = settings::shown();
            let keys = fields.iter().map(|o| o.def.key).collect::<Vec<_>>();
            let data = snapshot(name, renamed.as_deref(), &keys, true).map_err(|e| e.to_string())?;
            save(&path, None, &data).map_err(|e| e.to_string())?;
            save(&dir.join("selected.txt"), Some(&old), name).map_err(|e| e.to_string())?;
        }
        "LOAD" => load(&dir, &old, name, &read(&path)?)?,
        "DELETE" if name.to_lowercase() != old.trim().to_lowercase() => {
            document(name, &read(&path)?).map_err(|e| e.to_string())?;
            std::fs::remove_file(path).map_err(|e| e.to_string())?;
        }
        _ => return Err("Сначала выбери другой профиль".into()),
    }
    notify(&dir, act, name).map_err(|e| e.to_string())
}
