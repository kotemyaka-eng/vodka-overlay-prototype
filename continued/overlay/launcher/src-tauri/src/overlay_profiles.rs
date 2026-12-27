//! Optional F10 companion. The launcher owns JSON and the runner owns its own
//! VPC changes. A request is published after VPC + INI + selected.txt commit.
//! Serialise launcher-side writes using Launcher::settings_io.
use crate::{
    config::{Config, SettingsProfile},
    profiles::{self, Action},
    settings::{self, Values},
};
use anyhow::{Context, Result, ensure};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

const DEFAULT: &str = "Default";
const RETRY: &str = "F10 profile changed. Wait for the refresh and try again.";
const SPLIT: &str = "\n[bindings]\n";
const SHADOW: &str = "shadow_smoothing";

pub(crate) struct Bridge {
    root: PathBuf,
    presets: PathBuf,
}

fn opt(path: &Path) -> Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(v) => Ok(Some(v)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

fn update(path: &Path, old: Option<&str>, new: Option<&str>) -> Result<()> {
    if old == new {
        return Ok(());
    }
    let check = || {
        ensure!(opt(path)?.as_deref() == old, "{RETRY}");
        Ok(())
    };
    if let Some(text) = new {
        settings::persist_staged(settings::stage_write(path, text.as_bytes())?, path, check)
    } else {
        check()?;
        fs::remove_file(path)?;
        Ok(())
    }
}

#[derive(Default)]
struct Writes(Vec<(PathBuf, Option<String>, Option<String>)>);
impl Writes {
    fn plan(&mut self, path: PathBuf, after: Option<String>) -> Result<()> {
        let before = opt(&path)?;
        if before != after {
            self.0.push((path, before, after));
        }
        Ok(())
    }

    fn commit(&self) -> Result<()> {
        for (i, (path, before, after)) in self.0.iter().enumerate() {
            if let Err(err) = update(path, before.as_deref(), after.as_deref()) {
                for (p, from, to) in self.0[..i].iter().rev() {
                    update(p, to.as_deref(), from.as_deref()).context("profile-rollback")?;
                }
                return Err(err);
            }
        }
        Ok(())
    }
}

fn file_name(name: &str) -> Result<String> {
    profiles::valid_name(name)?;
    ensure!(
        name.trim() == name && !name.eq_ignore_ascii_case(DEFAULT),
        "profile-name"
    );
    let folded = name.to_lowercase();
    if name
        .chars()
        .all(|c| c.is_alphanumeric() || " _-().+".contains(c))
    {
        return Ok(format!("p-{folded}.vpc"));
    }
    ensure!(folded.len() <= 120, "profile-name");
    let hex: String = folded
        .as_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    Ok(format!("p-~{hex}.vpc"))
}

struct Vpc {
    name: String,
    values: Values,
    // Machine-local option carried only by F10, never by exported profiles.
    shadow: Option<String>,
    key: String,
    extras: String,
    bindings: String,
}
// The VPC header stores a Windows VK. Starting with 0.9.1 the body may also
// contain an independent, portable menu_key setting such as "f2".
fn menu_vk(values: &Values) -> Option<String> {
    let value = values.get("menu_key")?;
    let def = settings::SETTINGS.iter().find(|def| def.key == "menu_key")?;
    let i = def.choice_index(value)?;
    Some((def.choices[i].value as u8).to_string())
}

fn portable_settings(profile: &SettingsProfile) -> Values {
    let mut values = profile.settings.clone();
    if profile.launch.legacy_perf_overlay == Some(true) {
        values.entry("perf_overlay".into()).or_insert_with(|| "full".into());
    }
    values
}

fn assignment(line: &str) -> Option<&str> {
    let (key, _) = line.trim_start_matches('\u{feff}').split('#').next()?.split_once('=')?;
    Some(key.trim())
}

// Keep this PC's keyboard enable switch across profiles, even when importing
// pre-0.9.2 snapshots which still include it. Preserve INI comments and aliases.
fn portable_bindings(text: &str) -> String {
    text.trim_start_matches('\u{feff}')
        .split_inclusive('\n')
        .filter(|line| !assignment(line).is_some_and(|k| k.eq_ignore_ascii_case("Enabled")))
        .collect()
}

fn restore_bindings(local: &str, profile: &str) -> String {
    let mut result = portable_bindings(profile);
    for aliases in [&["Enabled"][..], &["GasRiseMs", "gas_rise_ms"], &["GasFallMs", "gas_fall_ms"]] {
        let matches = |s: &str| assignment(s).is_some_and(|k| aliases.iter().any(|a| k.eq_ignore_ascii_case(a)));
        if !result.lines().any(matches) {
            if let Some(line) = local.lines().rev().find(|line| matches(line)) {
                if !result.ends_with('\n') { result.push('\n'); }
                result.push_str(line.trim_start_matches('\u{feff}'));
                result.push('\n');
            }
        }
    }
    result
}

impl Vpc {
    fn parse(text: &str) -> Result<Self> {
        let utf8 = text.trim_start_matches('\u{feff}').replace("\r\n", "\n");
        let (header, bindings) = utf8.split_once(SPLIT).context("invalid-profile")?;
        let mut lines = header.lines();
        let name = lines
            .next()
            .and_then(|v| v.strip_prefix("VPC1 "))
            .context("invalid-profile")?;
        file_name(name)?;
        let key = lines
            .next()
            .and_then(|v| v.strip_prefix("menu_key="))
            .context("invalid-profile")?;
        ensure!(key.parse::<u8>().is_ok(), "invalid-profile");
        let body = lines.clone().collect::<Vec<_>>().join("\n");
        let extras = lines
            .filter(|s| s.starts_with("LARP_") || s.starts_with("VODKA_"))
            .map(|s| format!("{s}\n"))
            .collect();
        Ok(Self {
            name: name.into(),
            shadow: body.lines().filter_map(|s| s.strip_prefix("shadow_smoothing="))
                .filter(|s| matches!(*s, "on" | "off" | "default")).last().map(str::to_owned),
            values: settings::parse(&body).into_iter().filter(|(k, _)| settings::in_profiles(k)).collect(),
            key: key.into(),
            extras,
            bindings: portable_bindings(bindings),
        })
    }
    fn encode(&self, name: &str, values: &Values) -> String {
        let key = menu_vk(values).unwrap_or_else(|| self.key.clone());
        let mut out = format!("VPC1 {name}\nmenu_key={key}\n");
        for def in settings::SETTINGS
            .iter()
            .filter(|d| !d.at_launch() && !d.ini_only() && (d.in_profiles() || d.key == SHADOW))
        {
            let value = values
                .get(def.key)
                .map(String::as_str)
                .unwrap_or(settings::DEFAULT);
            out.push_str(def.key);
            out.push('=');
            out.push_str(value);
            out.push('\n');
        }
        out.push_str(&self.extras);
        out.push_str(SPLIT);
        out.push_str(&portable_bindings(&self.bindings));
        out
    }
}

impl Bridge {
    pub fn bindings_path(&self) -> PathBuf {
        self.root.join("bindings.ini")
    }

    pub fn migrate_bindings(&self, path: &mut PathBuf) -> bool {
        let legacy = self.root.with_file_name("VodkaPC").join("bindings.ini");
        if path.as_os_str().is_empty() || path.to_string_lossy().replace('/', "\\")
            .eq_ignore_ascii_case(&legacy.to_string_lossy())
        {
            *path = self.bindings_path();
            return true;
        }
        false
    }

    pub fn enabled() -> Option<Self> {
        if !cfg!(windows) || cfg!(test) {
            return None;
        }
        let root = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("VodkaPC-Continued");
        if !root.join("sync-v1.enabled").is_file() {
            return None;
        }
        Some(Self {
            presets: root.join("presets"),
            root,
        })
    }
    fn request(&self) -> Result<String> {
        settings::read_optional(&self.root.join("sync-request.txt"))
    }
    fn selected(&self) -> Result<String> {
        Ok(settings::read_optional(&self.presets.join("selected.txt"))?
            .trim()
            .into())
    }
    fn ack(&self) -> PathBuf {
        self.root.join("sync-ack.txt")
    }
    fn pending(&self) -> Result<Option<String>> {
        let token = self.request()?;
        if token.is_empty() || token == settings::read_optional(&self.ack())? {
            return Ok(None);
        }
        Ok(Some(token))
    }
    fn path(&self, name: &str) -> Result<PathBuf> {
        Ok(self.presets.join(file_name(name)?))
    }
    pub fn clear_to_write(&self) -> Result<()> {
        ensure!(self.pending()?.is_none(), "{RETRY}");
        Ok(())
    }
    pub fn check_config(&self, base: &Path, cfg: &Config) -> Result<()> {
        self.clear_to_write()?;
        if let Some(old) = Config::read_saved(base)? {
            ensure!(
                old.profiles == cfg.profiles
                    && (old.active_profile == cfg.active_profile
                        || (old.active_profile == DEFAULT
                            && cfg.active_profile.starts_with("Profile "))),
                "{RETRY}"
            );
        }
        Ok(())
    }
    fn current(&self) -> Result<Vpc> {
        let key = settings::read_optional(&self.root.join("menu-key.txt"))?;
        let key = key.trim().parse::<u8>().unwrap_or(121).to_string();
        let extras = settings::read_optional(&self.root.join("experiments.ini"))?
            .lines()
            .filter(|s| s.starts_with("VODKA_") || s.starts_with("LARP_"))
            .map(|s| format!("{s}\n"))
            .collect();
        let bindings = settings::read_optional(&self.root.join("bindings.ini"))?
            .trim_start_matches('\u{feff}')
            .to_owned();
        Ok(Vpc {
            name: String::new(),
            shadow: None,
            values: Values::new(),
            key,
            extras,
            bindings,
        })
    }

    // Consume every survivor, including inactive snapshots. An outgoing profile
    // must not read the INI after F10 has switched to the incoming one.
    fn consume(&self, base: &Path, mut cfg: Config, token: &str) -> Result<Config> {
        let active = self.selected()?;
        let old = cfg.active_profile.clone();
        let mut known = std::mem::take(&mut cfg.profiles);
        let mut tombstones = Vec::new();
        for entry in fs::read_dir(&self.root)? {
            let entry = entry?;
            let file = entry.file_name();
            let file = file.to_string_lossy();
            if !file.starts_with("sync-delete-")
                || !file.ends_with(".txt")
                || !entry.file_type()?.is_file()
            {
                continue;
            }
            let gone = fs::read_to_string(entry.path())?;
            if !gone.trim().is_empty() && !self.path(gone.trim())?.exists() {
                known.remove(gone.trim());
            }
            tombstones.push(entry.path());
        }
        let mut records = BTreeMap::new();
        for entry in fs::read_dir(&self.presets)? {
            let entry = entry?;
            let path = entry.path();
            if !entry.file_type()?.is_file()
                || path.extension().and_then(|s| s.to_str()) != Some("vpc")
            {
                continue;
            }
            let raw = fs::read_to_string(&path)?;
            if raw
                .lines()
                .next()
                .is_some_and(|s| s.eq_ignore_ascii_case("VPC1 Default"))
            {
                continue;
            }
            let v = Vpc::parse(&raw)?;
            if path != self.path(&v.name)? {
                continue;
            }
            records.insert(v.name, v.values);
        }
        if !active.is_empty() {
            ensure!(records.contains_key(&active), "{RETRY}");
            if old != DEFAULT && old != active && records.contains_key(&old) {
                known.insert(
                    old.clone(),
                    SettingsProfile {
                        launch: cfg.launch.portable(),
                        settings: Values::new(),
                    },
                );
            }
            if let Some(next) = known.remove(&active) {
                cfg.launch = next.launch.with_local_from(&cfg.launch);
                // F10 already applied the live settings to settings.ini.
                cfg.launch.legacy_perf_overlay = None;
            }
            cfg.active_profile = active.clone();
        }
        for (name, values) in records {
            if name == active {
                continue;
            }
            let profile = known
                .entry(name)
                .or_insert_with(|| SettingsProfile {
                    launch: cfg.launch.portable(),
                    settings: Values::new(),
                });
            profile.settings = values;
            profile.launch.legacy_perf_overlay = None;
            profile.store_overlay();
            profile.store_defaults();
        }
        cfg.profiles = known;
        ensure!(
            self.request()? == token && self.selected()? == active,
            "{RETRY}"
        );
        cfg.save(base)?;
        settings::atomic_write(&self.ack(), token.as_bytes())?;
        for path in tombstones {
            let _ = fs::remove_file(path);
        }
        Ok(cfg)
    }

    pub fn poll(&self, base: &Path) -> Result<Option<(Config, Values)>> {
        let Some(token) = self.pending()? else {
            return Ok(None);
        };
        let current = Config::read_saved(base)?.context("profile-data")?;
        let values = settings::load(&crate::config::data_dir(&current.paths.data_dir)?)?;
        Ok(Some((self.consume(base, current, &token)?, values)))
    }

    fn active(&self, cfg: &Config, values: &Values, reset_key: bool, writes: &mut Writes) -> Result<()> {
        let name = &cfg.active_profile;
        let mut live = self.current()?;
        if let Some(key) = menu_vk(values).or_else(|| reset_key.then(|| "121".to_owned())) {
            writes.plan(self.root.join("menu-key.txt"), Some(key.clone()))?;
            live.key = key;
        }
        if name != DEFAULT {
            let path = self.path(name)?;
            if let Some(raw) = opt(&path)? {
                let profile = Vpc::parse(&raw)?;
                ensure!(profile.name == *name, "profile-duplicate");
            }
            writes.plan(path, Some(live.encode(name, values)))?;
        }
        let selected = if name == DEFAULT { "" } else { name };
        writes.plan(self.presets.join("selected.txt"), Some(selected.to_owned()))
    }

    pub fn save_active(&self, cfg: &Config, values: &Values) -> Result<()> {
        let mut writes = Writes::default();
        self.active(cfg, values, false, &mut writes)?;
        self.clear_to_write()?;
        writes.commit()
    }

    pub fn refresh(&self, base: &Path, data_dir: &Path, values: &Values) -> Result<()> {
        self.refresh_settings(base, data_dir, values, &Values::new())
    }

    pub fn refresh_settings(&self, base: &Path, data_dir: &Path, values: &Values, changes: &Values) -> Result<()> {
        if let Some(cfg) = Config::read_saved(base)?
            && cfg.paths.data_dir == data_dir
        {
            let mut writes = Writes::default();
            let reset_key = changes.get("menu_key").is_some_and(|s| s == settings::DEFAULT);
            self.active(&cfg, values, reset_key, &mut writes)?;
            self.clear_to_write()?;
            writes.commit()?;
        }
        Ok(())
    }

    pub fn bootstrap(&self, base: &Path, config: &mut Config) -> Result<()> {
        if config.paths.data_dir.as_os_str().is_empty() {
            return Ok(());
        }
        if let Some(token) = self.pending()? {
            *config = self.consume(base, config.clone(), &token)?
        }
        let mut writes = Writes::default();
        let fallback = self.current()?;
        for (name, profile) in &config.profiles {
            if name == DEFAULT {
                continue;
            }
            let path = self.path(name)?;
            if !path.try_exists()? {
                writes.plan(path, Some(fallback.encode(name, &portable_settings(profile))))?;
            }
        }
        let name = &config.active_profile;
        let selected = if name == DEFAULT { "" } else { name.as_str() };
        if !selected.is_empty() && !self.path(selected)?.try_exists()? {
            let values = settings::load(&crate::config::data_dir(&config.paths.data_dir)?)?;
            writes.plan(
                self.path(selected)?,
                Some(fallback.encode(selected, &values)),
            )?;
        }
        writes.plan(self.presets.join("selected.txt"), Some(selected.into()))?;
        self.clear_to_write()?;
        writes.commit()
    }

    fn switch(
        &self,
        before: &Config,
        after: &Config,
        values: &mut Values,
        rename: bool,
        delete: bool,
    ) -> Result<()> {
        let mut writes = Writes::default();
        let old = &before.active_profile;
        let new = &after.active_profile;
        let current = self.current()?;
        let mut copy = None;
        if old != DEFAULT {
            let old_path = self.path(old)?;
            if rename || delete {
                if rename && let Some(src) = opt(&old_path)? {
                    copy = Some(Vpc::parse(&src)?);
                }
                if delete || self.path(new)? != old_path {
                    writes.plan(old_path, None)?;
                }
            } else if let Some(previous) = after.profiles.get(old) {
                let mut outgoing = portable_settings(previous);
                if let Some(shadow) = values.get(SHADOW) {
                    outgoing.insert(SHADOW.into(), shadow.clone());
                }
                writes.plan(old_path, Some(current.encode(old, &outgoing)))?;
            }
        }
        if new != DEFAULT {
            let path = self.path(new)?;
            let side = if let Some(source) = copy {
                ensure!(
                    !path.try_exists()? || path == self.path(old)?,
                    "profile-duplicate"
                );
                source
            } else if let Some(raw) = opt(&path)? {
                let v = Vpc::parse(&raw)?;
                ensure!(
                    v.name == *new && before.profiles.contains_key(new),
                    "profile-duplicate"
                );
                let mut effective = v;
                if let Some(shadow) = &effective.shadow
                    && values.get(SHADOW).map(String::as_str).unwrap_or(settings::DEFAULT) != shadow
                {
                    let ini = settings::path(&crate::config::data_dir(&after.paths.data_dir)?);
                    let raw = settings::read_optional(&ini)?;
                    let text = settings::rewrite(&raw, &Values::from([(SHADOW.into(), shadow.clone())]))?;
                    *values = settings::parse(&text);
                    writes.plan(ini, Some(text))?;
                }
                if effective.bindings.lines().any(|line| assignment(line).is_some()) {
                    effective.bindings = restore_bindings(&current.bindings, &effective.bindings);
                    let keys = crate::bindings::parse(&effective.bindings)?;
                    ensure!(!keys.keys.is_empty(), "invalid-profile");
                    writes.plan(
                        self.root.join("bindings.ini"),
                        Some(effective.bindings.clone()),
                    )?;
                } else {
                    effective.bindings = current.bindings.clone();
                }
                let mut extra = BTreeMap::new();
                for line in current.extras.lines().chain(effective.extras.lines()) {
                    if let Some((key, value)) = line.split_once('=') {
                        extra.insert(key, value);
                    }
                }
                effective.extras = extra
                    .iter()
                    .map(|(key, value)| format!("{key}={value}\n"))
                    .collect();
                if !effective.extras.is_empty() {
                    writes.plan(
                        self.root.join("experiments.ini"),
                        Some(effective.extras.clone()),
                    )?;
                }
                effective
            } else {
                current
            };
            let vk = menu_vk(values).unwrap_or_else(|| side.key.clone());
            writes.plan(self.root.join("menu-key.txt"), Some(vk))?;
            writes.plan(path, Some(side.encode(new, values)))?;
        }
        let selected = if new == DEFAULT { "" } else { new };
        writes.plan(self.presets.join("selected.txt"), Some(selected.to_owned()))?;
        self.clear_to_write()?;
        writes.commit()
    }

    // Keep the upstream profile editor in charge of the launch fields and
    // settings.ini. If the side files fail, restore just this operation in RAM.
    pub fn edit(&self, base: &Path, cfg: Config, action: Action) -> Result<(Config, Values)> {
        self.check_config(base, &cfg)?;
        let rename = matches!(action, Action::Rename(_));
        let delete = matches!(action, Action::Delete);
        let config_path = base.join("launcher-config.json");
        let ini = settings::path(&crate::config::data_dir(&cfg.paths.data_dir)?);
        let prev_ini = opt(&ini)?;
        let prev_config = opt(&config_path)?;
        let (after, mut values) = profiles::edit(base, cfg.clone(), action)?;
        let new_ini = opt(&ini)?;
        let new_config = opt(&config_path)?;
        if let Err(e) = self.switch(&cfg, &after, &mut values, rename, delete) {
            update(&ini, new_ini.as_deref(), prev_ini.as_deref()).context("profile-rollback")?;
            update(&config_path, new_config.as_deref(), prev_config.as_deref())
                .context("profile-rollback")?;
            return Err(e);
        }
        Ok((after, values))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn setup(root: &Path) -> (Bridge, Config) {
        let dir = root.join("VodkaPC-Continued");
        let p = dir.join("presets");
        fs::create_dir_all(&p).unwrap();
        let mut cfg = Config::default();
        cfg.paths.data_dir = root.join("data");
        cfg.paths.bindings = dir.join("bindings.ini");
        fs::write(
            &cfg.paths.bindings,
            "Enabled = 1\nA = Enter\nB = R\nMoveUp = W\n",
        )
        .unwrap();
        cfg.active_profile = "Натив".into();
        cfg.launch.vsync = true;
        cfg.save(root).unwrap();
        let bridge = Bridge {
            root: dir,
            presets: p,
        };
        (bridge, cfg)
    }
    fn put(path: &Path, text: &str) {
        settings::atomic_write(path, text.as_bytes()).unwrap();
    }
    fn lookup(path: &Path) -> Vpc {
        Vpc::parse(&fs::read_to_string(path).unwrap()).unwrap()
    }

    #[test]
    fn continued_profiles_keep_new_controls_and_machine_options() {
        let folder = tempfile::tempdir().unwrap();
        let base = folder.path();
        let (bridge, mut cfg) = setup(base);
        let mut old = base.join("VodkaPC/bindings.ini");
        assert!(bridge.migrate_bindings(&mut old));
        assert_eq!(old, cfg.paths.bindings);
        assert!(!bridge.migrate_bindings(&mut old));
        let keys = "Enabled = 1\nA = Enter\nNitro = N\n";
        put(&cfg.paths.bindings, keys);
        let experiments = bridge.root.join("experiments.ini");
        put(&experiments, "LARP_4K_UI_PLANE=1\n");
        cfg.launch.custom_env = "LARP_TEST=1".into();
        cfg.launch.no_letterbox = true;
        cfg.save(base).unwrap();
        let edits = Values::from([
            (SHADOW.into(), "off".into()), ("anti_lag".into(), "on".into()),
            ("first_person".into(), "vehicles".into()), ("frame_rate".into(), "25".into()),
            ("panel_position".into(), settings::DEFAULT.into()),
        ]);
        let first = settings::save(&cfg.paths.data_dir, &edits).unwrap();
        bridge.bootstrap(base, &mut cfg).unwrap();
        let (mut second, _) = bridge.edit(base, cfg, Action::Create("Copy".into())).unwrap();
        assert!(!second.profiles["Натив"].settings.contains_key(SHADOW));
        assert_eq!(second.profiles["Натив"].settings["anti_lag"], "on");
        put(&experiments, "LARP_4K_UI_PLANE=0\n");
        put(&second.paths.bindings, "Enabled = 1\nA = Enter\nNitro = G\n");
        second.launch.no_letterbox = false;
        second.save(base).unwrap();
        let next = settings::save(&second.paths.data_dir, &Values::from([
            (SHADOW.into(), "on".into()), ("anti_lag".into(), "off".into()),
        ])).unwrap();
        bridge.save_active(&second, &next).unwrap();
        let (first_cfg, loaded) = bridge.edit(base, second, Action::Select("Натив".into())).unwrap();
        assert_eq!(loaded, first);
        assert!(first_cfg.launch.no_letterbox);
        assert_eq!(first_cfg.launch.custom_env, "LARP_TEST=1");
        assert_eq!(fs::read_to_string(&experiments).unwrap(), "LARP_4K_UI_PLANE=1\n");
        assert!(fs::read_to_string(&first_cfg.paths.bindings).unwrap().contains("Nitro = N"));
        assert_eq!(lookup(&bridge.path("Copy").unwrap()).shadow.as_deref(), Some("on"));
        put(&bridge.root.join("sync-request.txt"), "42\tSAVE\tНатив");
        let (mut refreshed, _) = bridge.poll(base).unwrap().unwrap();
        assert!(!refreshed.profiles["Copy"].settings.contains_key(SHADOW));
        bridge.bootstrap(base, &mut refreshed).unwrap();
        assert_eq!(refreshed.launch.custom_env, "LARP_TEST=1");
    }

    #[test]
    fn menu_shortcut_header_is_not_a_setting() {
        let legacy = Vpc::parse("VPC1 Native\nmenu_key=112\n\n[bindings]\nA = Enter\n").unwrap();
        assert_eq!(legacy.key, "112");
        assert!(!legacy.values.contains_key("menu_key"));
        let existing = legacy.encode("Native", &legacy.values);
        assert!(existing.starts_with("VPC1 Native\nmenu_key=112\n"));
        assert!(!Vpc::parse(&existing).unwrap().values.contains_key("menu_key"));
        for (choice, vk) in [("f1","112"), ("f2","113"), ("f3","114"), ("f4","115"), ("f10","121")] {
            let values = Values::from([("menu_key".into(), choice.into())]);
            let result = Vpc::parse(&legacy.encode("Native", &values)).unwrap();
            assert_eq!(result.values, values);
            assert_eq!(result.key, vk);
        }
    }

    #[test]
    fn menu_legacy_key_survives_unrelated_edits_and_explicit_reset_restores_f10() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        let (bridge, mut cfg) = setup(root);
        let file = bridge.root.join("menu-key.txt");
        put(&file, "123");
        bridge.bootstrap(root, &mut cfg).unwrap();
        for (key, value, vk) in [("frame_pacing","off","123"), ("menu_key","f3","114"), ("menu_key","default","121")] {
            let changes = Values::from([(key.into(),value.into())]);
            let values = settings::save(&cfg.paths.data_dir,&changes).unwrap();
            bridge.refresh_settings(root,&cfg.paths.data_dir,&values,&changes).unwrap();
            assert_eq!(lookup(&bridge.path("Натив").unwrap()).key,vk);
            assert_eq!(fs::read_to_string(&file).unwrap(),vk);
        }
    }

    #[test]
    fn shared_profiles_preserve_local_controller_bindings_and_mod_profiles_v092() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        let (bridge, mut cfg) = setup(root);
        let mods = root.join("mod-profiles.json");
        let mod_state = r#"{"active":"Rain","profiles":{"Rain":{}}}"#;
        put(&mods, mod_state);
        cfg.launch.dlss_preset = "K".into();
        cfg.launch.rr_preset = "F".into();
        cfg.save(root).unwrap();
        let local = Values::from([
            ("controller_remap_cross".into(), "triangle / Y".into()),
            ("controller_speaker".into(), "both".into()),
        ]);
        let live = settings::save(&cfg.paths.data_dir, &local).unwrap();
        assert_eq!(live, local);
        bridge.bootstrap(root, &mut cfg).unwrap();
        let original = bridge.path("Натив").unwrap();
        assert!(!fs::read_to_string(&original).unwrap().contains("controller_"));
        let (mut second, _) = bridge.edit(root, cfg, Action::Create("Copy".into())).unwrap();
        second.launch.dlss_preset = "J".into();
        second.launch.rr_preset = "D".into();
        second.save(root).unwrap();
        put(&original, "VPC1 Натив\nmenu_key=121\ncontroller_speaker=main\n\n[bindings]\nEnabled = 1\nA = Enter\n");
        put(&second.paths.bindings, "Enabled = 0\nA = W\ngas_rise_ms = 550\nGasFallMs = 180 # local\n");
        let (active, after) = bridge.edit(root, second, Action::Select("Натив".into())).unwrap();
        assert_eq!(after, local);
        assert_eq!(active.launch.dlss_preset, "K");
        assert_eq!(active.launch.rr_preset, "F");
        assert_eq!(active.profiles["Copy"].launch.rr_preset, "D");
        let actual = fs::read_to_string(&active.paths.bindings).unwrap();
        let read = crate::bindings::parse(&actual).unwrap();
        assert!(!read.enabled);
        assert_eq!(read.gas_rise_ms, 550);
        assert!(actual.contains("GasFallMs = 180 # local"));
        assert!(actual.contains("A = Enter"));
        let synced = fs::read_to_string(&original).unwrap();
        assert!(!synced.contains("Enabled =") && !synced.contains("controller_"));
        assert!(synced.contains("gas_rise_ms = 550"));
        assert_eq!(fs::read_to_string(mods).unwrap(), mod_state);
    }

    #[test]
    fn explicit_keyboard_gas_takes_precedence_over_legacy_fallback() {
        let text = restore_bindings(
            "\u{feff}Enabled = 1\r\nGasRiseMs = 500\r\ngas_fall_ms = 100\r\n",
            "ENABLED=0\nA = Enter\ngas_rise_ms = 0\nGasFallMs = 0",
        );
        let parsed = crate::bindings::parse(&text).unwrap();
        assert!(parsed.enabled);
        assert_eq!(parsed.gas_rise_ms, 0);
        assert!(text.contains("GasFallMs = 0"));
        assert!(!text.contains("500") && !text.contains("100"));
    }

    #[test]
    fn shared_profiles_round_trip_new_v091_settings() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        let (bridge, mut cfg) = setup(root);
        let original = bridge.path("Натив").unwrap();
        let edits = Values::from([
            ("perf_overlay".into(),"full".into()),("raw_reflections".into(),"on".into()),
            ("first_person_key".into(),"off".into()),("menu_key".into(),"f2".into())
        ]);
        let active = settings::save(&cfg.paths.data_dir,&edits).unwrap();
        bridge.save_active(&cfg,&active).unwrap();
        let (next,_) = bridge.edit(root,cfg,Action::Create("Copy".into())).unwrap();
        cfg = next;
        assert_eq!(cfg.profiles["Натив"].launch.legacy_perf_overlay, Some(true));
        assert_eq!(lookup(&original).values, edits);
        let simple = Values::from([("perf_overlay".into(),"simple".into()),("menu_key".into(),"f3".into())]);
        let live = settings::save(&cfg.paths.data_dir,&simple).unwrap();
        bridge.save_active(&cfg,&live).unwrap();
        let (cfg, values) = bridge.edit(root,cfg,Action::Select("Натив".into())).unwrap();
        assert_eq!(values,edits);
        assert_eq!(fs::read_to_string(bridge.root.join("menu-key.txt")).unwrap(),"113");
        assert_eq!(cfg.profiles["Copy"].settings["perf_overlay"],"simple");
        let (cfg, _) = bridge.edit(root,cfg,Action::Select("Copy".into())).unwrap();
        let full = &cfg.profiles["Натив"];
        assert_eq!(full.launch.legacy_perf_overlay,Some(true));
        fs::remove_file(&original).unwrap();
        let mut cfg = cfg;
        bridge.bootstrap(root,&mut cfg).unwrap();
        assert_eq!(lookup(&original).values,edits);
        let mut updated=edits;
        for mode in ["off","simple","full","off"] {
            updated.insert("perf_overlay".into(),mode.into());
            put(&original,&bridge.current().unwrap().encode("Натив",&updated));
            put(&bridge.root.join("sync-request.txt"),&format!("tick-{mode}-{}",mode.len()));
            let (after,_) = bridge.poll(root).unwrap().unwrap();
            let profile=&after.profiles["Натив"];
            assert_eq!(profile.launch.legacy_perf_overlay,(mode=="full").then_some(true));
            assert_eq!(profile.settings.get("perf_overlay").map(String::as_str),(mode=="simple").then_some("simple"));
        }
    }

    #[test]
    fn shared_profiles_round_trip_new_v090_settings() {
        let folder = tempfile::tempdir().unwrap();
        let root = folder.path();
        let (bridge, mut config) = setup(root);
        let original = bridge.path("Натив").unwrap();
        let mut edits = Values::new();
        for key in [
            "frame_pacing",
            "texture_sharpness",
            "anisotropic_filtering",
            "full_reflections",
            "color_filter",
            "panel_key",
            "neural_rendering_passes",
            "neural_rendering_style",
            "neural_rendering_strength",
            "neural_rendering_detail",
            "neural_rendering_local_tone",
            "neural_rendering_skin_detail",
            "neural_rendering_auto_mask",
            "neural_rendering_preset",
        ] {
            let def = settings::SETTINGS.iter().find(|def| def.key == key).unwrap();
            edits.insert(key.into(), def.choices.last().unwrap().text.into());
        }
        bridge.bootstrap(root, &mut config).unwrap();
        let active = settings::save(&config.paths.data_dir, &edits).unwrap();
        bridge.save_active(&config, &active).unwrap();
        assert_eq!(lookup(&original).values, edits);
        let (config, _) = bridge.edit(root, config, Action::Create("Copy".into())).unwrap();
        let reset = edits.keys().map(|key| (key.clone(), settings::DEFAULT.into())).collect();
        let blank = settings::save(&config.paths.data_dir, &reset).unwrap();
        bridge.save_active(&config, &blank).unwrap();
        assert!(lookup(&bridge.path("Copy").unwrap()).values.is_empty());
        let (_, restored) = bridge.edit(root, config, Action::Select("Натив".into())).unwrap();
        assert_eq!(restored, edits);
        assert_eq!(lookup(&original).values, edits);
    }

    #[test]
    fn imports_latest_f10_selection_and_preserves_local_choices() {
        let folder = tempfile::tempdir().unwrap();
        let base = folder.path();
        let (b, mut cfg) = setup(base);
        let mut next = SettingsProfile::default();
        next.launch.vsync = false;
        cfg.profiles.insert("Ультра".into(), next);
        cfg.launch.ultimate_edition = true;
        cfg.launch.auto_runtimes = false;
        cfg.launch.ultrawide = true;
        cfg.save(base).unwrap();
        let path = settings::path(&cfg.paths.data_dir);
        put(&path, "[picture]\nright_stick_sensitivity = 50%\n");
        put(
            &b.path("Натив").unwrap(),
            "VPC1 Натив\nmenu_key=121\nright_stick_sensitivity=130%\n\n[bindings]\nA=Enter\n",
        );
        put(
            &b.path("Ультра").unwrap(),
            "VPC1 Ультра\nmenu_key=121\nright_stick_sensitivity=50%\n\n[bindings]\nA=Enter\n",
        );
        put(&b.presets.join("selected.txt"), "Ультра");
        put(&b.root.join("sync-request.txt"), "1\tLOAD\tУльтра");
        assert!(b.check_config(base, &cfg).is_err());
        b.bootstrap(base, &mut cfg).unwrap();
        assert_eq!(cfg.active_profile, "Ультра");
        assert!(!cfg.launch.vsync);
        assert!(cfg.launch.ultimate_edition);
        assert!(!cfg.launch.auto_runtimes);
        assert!(cfg.profiles["Натив"].launch.ultrawide);
        assert!(!cfg.launch.ultrawide);
        assert_eq!(
            cfg.profiles["Натив"].settings["right_stick_sensitivity"],
            "130%"
        );
        assert!(cfg.profiles["Натив"].launch.vsync);
        assert!(b.poll(base).unwrap().is_none());
        put(&path, "[picture]\nright_stick_sensitivity = 175%\n");
        b.refresh(
            base,
            &cfg.paths.data_dir,
            &settings::load(&cfg.paths.data_dir).unwrap(),
        )
        .unwrap();
        let u = b.path("Ультра").unwrap();
        assert_eq!(lookup(&u).values["right_stick_sensitivity"], "175%");
        fs::remove_file(b.path("Натив").unwrap()).unwrap();
        put(&b.root.join("sync-delete-2.txt"), "Натив");
        put(&b.root.join("sync-request.txt"), "3\tSAVE\tУльтра");
        let (fresh, _) = b.poll(base).unwrap().unwrap();
        assert!(fresh.profiles.is_empty());
        assert!(b.check_config(base, &cfg).is_err());
    }
    #[test]
    fn edit_switch_rename_delete_and_default() {
        let folder = tempfile::tempdir().unwrap();
        let base = folder.path();
        let (b, mut cfg) = setup(base);
        let path = settings::path(&cfg.paths.data_dir);
        put(&path, "[picture]\nright_stick_sensitivity = 130%\n");
        let exp = b.root.join("experiments.ini");
        put(&exp, "VODKA_BATCH_DETILE=1\n");
        b.bootstrap(base, &mut cfg).unwrap();
        let original = b.path("Натив").unwrap();
        assert_eq!(lookup(&original).values["right_stick_sensitivity"], "130%");
        let (cfg, _) = b.edit(base, cfg, Action::Create("Ультра".into())).unwrap();
        put(&cfg.paths.bindings, "Enabled = 1\nA = W\nB = Q\n");
        put(&exp, "VODKA_BATCH_DETILE=0\n");
        let values = settings::save(
            &cfg.paths.data_dir,
            &Values::from([("right_stick_sensitivity".into(), "50%".into())]),
        )
        .unwrap();
        b.save_active(&cfg, &values).unwrap();
        let (cfg, _) = b.edit(base, cfg, Action::Select("Натив".into())).unwrap();
        assert!(
            fs::read_to_string(&cfg.paths.bindings)
                .unwrap()
                .contains("Enter")
        );
        assert_eq!(fs::read_to_string(&exp).unwrap(), "VODKA_BATCH_DETILE=1\n");
        assert_eq!(
            settings::load(&cfg.paths.data_dir).unwrap()["right_stick_sensitivity"],
            "130%"
        );
        let (cfg, _) = b.edit(base, cfg, Action::Rename("Test/é".into())).unwrap();
        assert!(!original.exists());
        let target = b.path("Test/é").unwrap();
        assert_eq!(target.parent(), Some(b.presets.as_path()));
        assert_eq!(lookup(&target).name, "Test/é");
        let (cfg, _) = b.edit(base, cfg, Action::Delete).unwrap();
        assert_eq!(cfg.active_profile, "Default");
        assert!(!target.exists());
        assert_eq!(b.selected().unwrap(), "");
        let (cfg, _) = b.edit(base, cfg, Action::Select("Ультра".into())).unwrap();
        assert_eq!(
            settings::load(&cfg.paths.data_dir).unwrap()["right_stick_sensitivity"],
            "50%"
        );
    }
    #[test]
    fn conflict_rolls_back_without_overwriting_other_profile() {
        let folder = tempfile::tempdir().unwrap();
        let base = folder.path();
        let (b, mut cfg) = setup(base);
        b.bootstrap(base, &mut cfg).unwrap();
        let collision = b.path("occupied").unwrap();
        put(&collision, "unknown payload");
        assert!(
            b.edit(base, cfg.clone(), Action::Create("occupied".into()))
                .is_err()
        );
        assert_eq!(Config::read_saved(base).unwrap().unwrap(), cfg);
        assert_eq!(fs::read_to_string(collision).unwrap(), "unknown payload");
        assert_eq!(b.selected().unwrap(), "Натив");
        assert!(file_name("Default").is_err());
        assert!(file_name("\u{200B}\u{2800}").is_err());
        assert!(file_name("abc\tdef").is_err());
        assert!(file_name(&"😀".repeat(40)).is_err());
    }
    #[test]
    #[ignore = "Requires synthetic runner fixture directory"]
    fn import_runner_fixture() {
        let base = PathBuf::from(std::env::var_os("VODKA_FIXTURE").unwrap())
            .canonicalize()
            .unwrap();
        assert_eq!(
            base,
            PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap())
                .canonicalize()
                .unwrap()
        );
        assert!(base.components().any(|c| matches!(c.as_os_str().to_str(), Some("qa25" | "qa"))));
        let src = base.join("VodkaPC-Continued");
        let folder = tempfile::tempdir().unwrap();
        let (b, mut cfg) = setup(folder.path());
        for entry in fs::read_dir(src.join("presets")).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_file() {
                fs::copy(entry.path(), b.presets.join(entry.file_name())).unwrap();
            }
        }
        fs::copy(
            src.join("sync-request.txt"),
            b.root.join("sync-request.txt"),
        )
        .unwrap();
        for filename in ["experiments.ini", "bindings.ini", "menu-key.txt"] {
            if src.join(filename).is_file() {
                fs::copy(src.join(filename), b.root.join(filename)).unwrap();
            }
        }
        let active = lookup(&b.path("Натив").unwrap());
        assert_eq!(active.values["right_stick_sensitivity"], "130%");
        let text = settings::apply_profile("", &active.values).unwrap();
        put(&settings::path(&cfg.paths.data_dir), &text);
        b.bootstrap(folder.path(), &mut cfg).unwrap();
        assert_eq!(cfg.active_profile, "Натив");
        assert_eq!(
            cfg.profiles["Ультра"].settings["right_stick_sensitivity"],
            "50%"
        );
        let vals = settings::save(
            &cfg.paths.data_dir,
            &Values::from([("left_stick_sensitivity".into(), "80%".into())]),
        )
        .unwrap();
        b.refresh(folder.path(), &cfg.paths.data_dir, &vals)
            .unwrap();
        let latest = lookup(&b.path("Натив").unwrap());
        assert_eq!(latest.values["left_stick_sensitivity"], "80%");
        assert_eq!(latest.values["right_stick_sensitivity"], "130%");
        let output = base.join("return");
        fs::create_dir(&output).unwrap();
        let out = output.join("VodkaPC-Continued/presets");
        fs::create_dir_all(&out).unwrap();
        for name in ["Натив", "Ультра"] {
            fs::copy(b.path(name).unwrap(), out.join(file_name(name).unwrap())).unwrap();
        }
        fs::copy(b.presets.join("selected.txt"), out.join("selected.txt")).unwrap();
        fs::copy(
            settings::path(&cfg.paths.data_dir),
            output.join("settings.ini"),
        )
        .unwrap();
    }
}
