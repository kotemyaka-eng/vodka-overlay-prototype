//! Modern menu. The companion draws the panel; only the normal settings
//! thread accepts edits. The renderer never receives a file path to write.
use super::*;
use larp_game::settings::Target;
use controls::{count as control_choice_count,index as control_current_idx};

fn control_choice_text(row: ControlRow, idx: usize) -> String {
    use larp_overlay::settings::Control;
    match row {
        Id::SprintMode=>mnk::SprintMode::ALL[idx].as_str().to_owned(),
        Id::PromptStyle=>mnk::PromptMode::ALL[idx].as_str().to_owned(),
        Id::VehicleAutoCenter=>["off","auto (1.5s)","on"][idx].to_owned(),
        _=>match controls::control(row,Some(idx),false) {
            Control::Slider{value,..}|Control::Stepper{value,..}=>value,
            Control::Switch(on)=>if on{"on"}else{"off"}.into(),
            _=>String::new()
        }
    }
}

pub(super) fn suspend(s:&mut State)->bool{
    if !s.menu.desktop.open{return false}
    s.menu.held=!0;
    let d=&mut s.menu.desktop;
    d.repeat=None;
    d.wait_release=true;
    d.find_held=false;
    if d.recording.take().is_some(){
        d.capture=None;
        mnk::set_capturing_rebind(false);
        send(s,snapshot(s));
    }
    WHEEL.store(0,Relaxed);
    true
}

use super::super::experiments;
use std::io::{BufReader, Write};
use larp_gpu::exclusive;
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicI32, AtomicU8, Ordering::Relaxed};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};

const F10: u8 = 0x79;
static TOGGLE_KEY: OnceLock<AtomicU8> = OnceLock::new();
static WHEEL: AtomicI32 = AtomicI32::new(0);

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tracing_takes_the_desktop_only_outside_a_modal_edit() {
        if !super::super::tests::isolated(&[("VODKA_PT_FULL", "1")]) { return; }
        let mut s = super::super::tests::closed_menu();
        s.menu.desktop.open = true;
        s.menu.desktop.recording = Some(0);
        let now = Instant::now();
        assert_eq!(pathtracing::poll(&mut s, 0, &[0x70], now), None);
        assert!(s.menu.desktop.open);
        s.menu.desktop.recording = None;
        pathtracing::poll(&mut s, 0, &[], now);
        assert_eq!(pathtracing::poll(&mut s, 0, &[0x70], now), Some(true));
        assert!(!s.menu.desktop.open);
        assert_eq!(pathtracing::poll(&mut s, TOGGLE, &[F10], now), None);
        assert_eq!(s.menu.held & TOGGLE, 0);
    }

    #[test]
    #[ignore = "UI integration test with the companion next to the test executable"]
    fn panel_roundtrip() {
        let dir = std::path::PathBuf::from(std::env::var_os("VODKA_FIXTURE").unwrap());
        super::super::super::load(dir.join("settings.ini"));
        let key = |vk, mask| {
            assert!(input_with_keys(mask,true,&[vk]));
            input_with_keys(0,false,&[]);
        };
        let wait_for = |expected: &str| {
            let until=Instant::now()+Duration::from_secs(8);
            while Instant::now()<until {
                input_with_keys(0,false,&[]);
                if std::fs::read_to_string(dir.join("settings.ini")).unwrap().contains(expected) {return;}
                std::thread::sleep(Duration::from_millis(12));
            }
            panic!("panel did not set {expected}");
        };
        key(F10,TOGGLE);
        key(39,RIGHT);
        wait_for("frame_generation = 3x");
        key(37,LEFT);
        wait_for("frame_generation = 2x");
        key(27,BACK);
        for _ in 0..100 {
            if !input_with_keys(0,false,&[]){break;}
            std::thread::sleep(Duration::from_millis(12));
        }
        assert!(!state().as_ref().unwrap().menu.desktop.open);
        key(F10,TOGGLE);
        assert!(state().as_ref().unwrap().menu.desktop.open);
        key(F10,TOGGLE);
        assert!(!state().as_ref().unwrap().menu.desktop.open);
        *state()=None;
    }
    #[test]
    fn modern_categories_and_future_options() {
        assert_eq!(category("upscaler_mode"), 2);
        assert_eq!(category("neural_rendering"), 2);
        assert_eq!(category("neural_rendering_scale"), 2);
        assert_eq!(category("future_shadow_option"), 6);
        assert_eq!(category("frame_warp"), 6);
        assert_eq!(category("anti_lag"), 2);
        assert_eq!(category("shadow_smoothing"), 3);
        let rows = keyboard_rows();
        assert_eq!(rows[52], ControlRow::AircraftBumperYaw);
        assert_eq!(rows[53], ControlRow::AircraftTenkeyless);
        assert_eq!(rows[54], ControlRow::GasRamp);
        let ControlRow::Bind(i) = rows[55] else { panic!("missing nitro binding") };
        assert_eq!(mnk::CONTROLS[i].key,"Nitro");
        assert!(ru::binding("Nitro").is_some());
        assert!(valid_key(F10));
        assert!(!valid_key(27));
        assert_eq!(ru::value("quality"), "Качество");
    }

    #[test]
    #[ignore = "Separate process with an isolated bindings file and game settings"]
    fn desktop_controls_092(){
        let dir=std::path::PathBuf::from(std::env::var_os("VODKA_FIXTURE").unwrap());
        assert_eq!(std::env::var_os("LOCALAPPDATA").unwrap(),dir.as_os_str());
        assert_eq!(std::env::var_os("LARP_MNK_BINDINGS").unwrap(),dir.join("bindings.ini").as_os_str());
        super::super::super::load(dir.join("settings.ini"));
        let mut guard=state();
        let s=guard.as_mut().unwrap();
        let selected=|s:&State,id:&str|->String{
            snapshot(s).lines().find(|line|line.split('\t').nth(2)==Some(id)).unwrap().split('\t').nth(6).unwrap().to_owned()
        };
        assert_eq!(s.opts.iter().filter(|o|o.def.key.starts_with("controller_")).count(),114);
        assert!(snapshot(s).contains("Плавный газ"));
        assert_eq!(selected(s,"p0"),"0");
        assert_eq!(selected(s,"p1"),"2");
        set(s,"p0",2);
        assert_eq!(selected(s,"p0"),"2");
        assert_eq!(selected(s,"p1"),"0");
        assert_eq!(selected(s,"p14"),"0");
        set(s,"p0",255);
        assert_eq!(selected(s,"p0"),"2");
        let p=dir.join("VodkaPC-Continued/presets");
        std::fs::create_dir_all(&p).unwrap();
        presets::command(s,"NEW","PadCheck").unwrap();
        let snapshot=std::fs::read_to_string(p.join("p-padcheck.vpc")).unwrap();
        assert!(!snapshot.lines().any(|l|l.starts_with("controller_")));
        change::reset_remaps(s);
        assert_eq!(selected(s,"p0"),"0");
        assert_eq!(selected(s,"p1"),"2");
        let at=keyboard_rows().iter().position(|row|matches!(row,ControlRow::GasRamp)).unwrap();
        let id=format!("c{at}");
        for (i,ms) in [0,300,500,700,1000,1500].into_iter().enumerate(){
            set(s,&id,i);
            assert_eq!(mnk::gas_rise_ms(),ms);
            assert_eq!(selected(s,&id),i.to_string());
        }
    }

    #[test]
    #[ignore = "Separate process with a disposable settings folder"]
    fn export_panel_fixture() {
        let dir = std::path::PathBuf::from(std::env::var_os("VODKA_FIXTURE").unwrap());
        super::super::super::load(dir.join("settings.ini"));
        let mut guard = state();
        let s = guard.as_mut().unwrap();
        let data = snapshot(s);
        assert!(data.contains("Reflex 2 Frame Warp"));
        assert!(data.contains("First-person FOV"));
        assert!(data.contains("Performance overlay size"));
        let mut added=0;
        for opt in &s.opts {
            let def=opt.def;
            if !compact_setting(def.key) {continue;}
            let cols:Vec<_>=data.lines().find(|line|line.split('\t').nth(3)==Some(def.key)).unwrap().split('\t').collect();
            assert_ne!(cols[1],"6","unexpected category for {}",def.key);
            let default=def.layer_default().unwrap();
            let at=cols[6].parse::<usize>().unwrap();
            assert_eq!(def.choices[at-1].text,default,"wrong default for {}",def.key);
            assert_eq!(cols[7].split('|').count(),def.choices.len());
            assert_eq!(cols[10].split('|').count(),def.choices.len());
            added+=1;
        }
        assert_eq!(added,20);
        assert!(data.contains("AMD Anti-Lag 2"));
        assert!(data.contains("Сглаживание теней от ламп"));
        assert!(data.contains("3=Только в транспорте"));
        assert!(data.contains("3=In vehicles"));
        assert!(data.contains("x16\tLARP_4K_UI_PLANE"));
        assert!(data.contains("c55\tcontrol55"));
        assert!(data.contains("Генератор кадров"));
        assert!(data.contains("|2=25|3=30|4=40|5=60|6=120\t") && data.contains("|3=NIS\t"));
        for field in ["menu_scale","overlay_opacity","panel_position"]{
            assert!(!data.contains(&format!("\t{field}\t")));
        }
        let pos=|k:&str|s.opts.iter().position(|o|o.def.key==k).unwrap();
        let fg=pos("frame_generation");
        let engine=pos("frame_generator");
        let sharp=pos("upscaler_sharpener");
        let cap=pos("frame_rate");
        use larp_gpu::dlssfg::{Backend,Cap,Blocked,Live};
        let available=|n| Ok(Cap{most:n,known:true});
        s.menu.frame_gen=Live{running:Some((Backend::Fsr,2)),auto:Some(Backend::Dlss),upscaling:true,
            generators:[available(4),available(2),Err(Blocked::NotInstalled)],..Live::default()};
        set(s,&format!("g{engine}"),2);
        set(s,&format!("g{fg}"),3);
        let packet=framegen::desktop_packet(s);
        assert!(packet.starts_with("FG\tFSR 2×\tDLSS, FSR\tDLSS\t") && packet.contains("Максимум 2×") && packet.contains("FSR supports up to 2x"),"{packet}");
        assert_eq!(packet.split('\t').count(),8);
        set(s,&format!("g{sharp}"),3);
        set(s,&format!("g{cap}"),6);
        assert_eq!(s.opts[sharp].wanted,Some(2));
        assert_eq!(s.opts[cap].wanted,Some(5));

        assert_eq!(
            data.lines().filter(|x| x.starts_with("ROW\t")).count(),
            s.opts.iter().filter(|o|!local_design(o.def.key)&&o.def.key!="menu_key"&&!o.def.key.starts_with("controller_remap_")).count() + catalog::PAD_ACTIONS.len() + keyboard_rows().len() - 1 + experiments::COUNT
        );
        std::fs::write(dir.join("menu.tsv"), data).unwrap();
        let idx = s
            .opts
            .iter()
            .position(|o| o.def.key == "upscaler_sharpening")
            .unwrap();
        let id = format!("g{idx}");
        let old = s.opts[idx].wanted;
        let next = if old == Some(0) { 2 } else { 1 };
        set(s, &id, next);
        assert_eq!(s.opts[idx].wanted, Some(next - 1));
        set(s, &id, usize::MAX);
        assert_eq!(s.opts[idx].wanted, Some(next - 1));
        assert!(
            std::fs::read_to_string(&s.path)
                .unwrap()
                .contains("upscaler_sharpening")
        );
    }
}

fn preferences() -> Option<std::path::PathBuf> {
    Some(
        std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join("VodkaPC-Continued")
            .join("menu-key.txt"),
    )
}

pub(in crate::settings) fn set_saved_key(key: u8) {
    TOGGLE_KEY.get_or_init(||AtomicU8::new(F10)).store(key,Relaxed);
}
pub(super) fn valid_key(key: u8) -> bool {
    matches!(key, 0x30..=0x39 | 0x41..=0x5a | 0x70..=0x73 | 0x7a..=0x7b | 0x79 | 0x2d | 0x24 | 0x23 | 0xc0)
}

pub(super) fn configured_hotkey() -> u8 {
    let native = crate::modules::gameinput::menu_key();
    if native != F10 { return native; }
    stored_hotkey()
}

pub(in crate::settings) fn saved_or_default() -> u8 {
    preferences()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| text.trim().parse().ok())
        .filter(|&key| valid_key(key))
        .unwrap_or(F10)
}

pub(super) fn stored_hotkey() -> u8 {
    TOGGLE_KEY.get_or_init(|| AtomicU8::new(saved_or_default())).load(Relaxed)
}

pub(crate) fn hotkey() -> u8 {
    let saved = configured_hotkey();
    // F10 is excluded from the upstream HUD-key choices. Keep it reachable
    // when an older profile happens to reuse the new performance key.
    if crate::modules::gameinput::is_perf_key(saved) || crate::modules::gameinput::path_tracing_key(saved) {
        F10
    } else {
        saved
    }
}

pub(crate) fn scroll(delta: i32) {
    WHEEL.fetch_add(delta, Relaxed);
}

struct Channel {
    send: Sender<String>,
    receive: Receiver<String>,
}

#[derive(Default)]
pub(super) struct Session {
    sync_checked: Option<Instant>,
    seen_bindings: u64,
    nr_checked: Option<Instant>,
    nr_status: String,
    fg_status: String,
    trial: Option<Trial>,
    inframe: bool,
    no_panel_since: Option<Instant>,
    channel: Option<Channel>,
    open: bool,
    fallback: bool,
    recording: Option<usize>,
    wait_release: bool,
    capture: Option<Rebind>,
    repeat: Option<(u32, Instant)>,
    naming: bool,
    find_held: bool,
    previous_keys: Vec<u8>,
}

fn start() -> std::io::Result<Channel> {
    let exe = std::env::current_exe()?.with_file_name("VodkaMenu.exe");
    let mut child = Command::new(exe)
        .arg(std::process::id().to_string())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut input = child.stdin.take().unwrap();
    let output = child.stdout.take().unwrap();
    let (send, from_game) = mpsc::channel::<String>();
    let (from_panel, receive) = mpsc::channel();
    std::thread::Builder::new()
        .name("menu-out".into())
        .spawn(move || {
            for line in from_game {
                if writeln!(input, "{line}").is_err() {
                    break;
                }
            }
        })?;
    std::thread::Builder::new()
        .name("menu-in".into())
        .spawn(move || {
            larp_gpu::desktop::read(BufReader::new(output),true,|line|from_panel.send(line).is_ok());
            drop(from_panel);
            let _ = child.wait();
        })?;
    Ok(Channel { send, receive })
}

fn send(s: &State, message: String) {
    if let Some(pipe) = &s.menu.desktop.channel {
        let _ = pipe.send.send(message);
    }
}

pub(super) fn clean(s: &str) -> String {
    s.replace(['\n', '\r', '\t', '|'], " ")
}

pub(super) fn local_design(key:&str)->bool{matches!(key,"panel_position"|"overlay_opacity"|"menu_scale")}

fn category(key: &str) -> u8 {
    if key.starts_with("controller_") {return 5;}
    if ru::setting(key).is_none() {
        return 6;
    }
    match key {
        "left_stick_sensitivity" | "left_stick_curve" | "right_stick_sensitivity" | "right_stick_curve" => 5,
        key if key.starts_with("neural_rendering_") => 2,
        "frame_pacing" | "panel_scale" | "panel_key" | "perf_overlay" => 0,
        "raw_reflections" => 2,
        "first_person_key" => 1,
        "texture_sharpness" | "anisotropic_filtering" | "color_filter" => 1,
        "full_reflections" => 3,
        "resolution" | "display_mode" | "hdr" | "frame_rate" | "gamma" | "sync_interval"
        | "desired_fps" | "hdr_peak_brightness" | "hdr_black_level" | "hdr_brightness"
        | "hdr_paper_white" | "perf_alerts" => 0,
        "upscaler"
        | "upscaler_mode"
        | "upscaler_sharpening"
        | "upscaler_sharpener"
        | "ray_reconstruction"
        | "neural_rendering"
        | "frame_generation"
        | "frame_generator"
        | "anti_lag"
        | "reflex" => 2,
        "draw_scale"
        | "crowd_density"
        | "traffic_density"
        | "tree_quality"
        | "grass_lod"
        | "water_quality"
        | "vehicle_max_texture_quality"
        | "vehicle_hd_count"
        | "vehicle_lod_bias"
        | "water_lighting_quality"
        | "water_reflection_res_x"
        | "water_reflection_res_y"
        | "water_reflection_ssr"
        | "water_simulation_quality"
        | "water_surface_wave_sim_quality"
        | "water_tessellation_quality"
        | "tree_tessellation_enabled"
        | "lod_scale" => 4,
        "global_illumination_quality"
        | "lighting_quality"
        | "reflection_quality"
        | "mirror_quality" => 3,
        k if k.contains("shadow") => 3,
        "texture_detail"
        | "depth_of_field"
        | "first_person"
        | "vignette"
        | "aim_vignette"
        | "dark_edges"
        | "heat_haze"
        | "scaling_mode"
        | "taa"
        | "motion_blur"
        | "motion_blur_limit"
        | "motion_blur_scale"
        | "graphics_quality_preset"
        | "texture_quality"
        | "particle_quality" => 1,
        _ => 6,
    }
}

fn control_info(row: ControlRow) -> (&'static str, &'static str) {
    match row {
        ControlRow::AimSensitivity => (
            "Чувствительность мыши",
            "Точность движения прицела. Клавиши [ и ] меняют чувствительность во время игры.",
        ),
        ControlRow::StickSensitivity => (
            "Мышь в режиме правого стика",
            "Скорость мыши в колесе оружия и при управлении правым стиком.",
        ),
        ControlRow::InvertY => (
            "Инверсия по вертикали",
            "Меняет направление движения камеры по вертикали.",
        ),
        ControlRow::SprintMode => (
            "Режим бега",
            "Способ имитации бега при удержании назначенной клавиши.",
        ),
        ControlRow::KeyboardDriving => (
            "Вождение с клавиатуры",
            "Газ, тормоз и ручник в транспорте. F5 временно включает пеший режим.",
        ),
        ControlRow::VehicleAutoCenter => (
            "Возврат камеры",
            "Камера автоматически поворачивается вслед за транспортом.",
        ),
        ControlRow::NativeActions => (
            "Дополнительные действия ПК",
            "Отдельные клавиши для фар, смены плеча и других действий.",
        ),
        ControlRow::AircraftBumperYaw => (
            "Рыскание на LB/RB",
            "При полёте LB/RB или L1/R1 поворачивают самолёт, X или квадрат открывает выбор оружия, A или крест отвечает за огонь. Нужны дополнительные действия ПК.",
        ),
        ControlRow::AircraftTenkeyless => (
            "Полёт без цифрового блока",
            "При включённом рыскании на LB/RB клавиши обзора управляют тангажом и креном. По умолчанию это I/K и J/L.",
        ),
        ControlRow::GasRamp => (
            "Плавный газ",
            "Время до полного газа при удержании W в машине или лодке. Начни с 700 мс. В режиме «Выкл.» сразу подаётся полный газ.",
        ),
        ControlRow::WheelWeaponSwitch => (
            "Смена оружия колесом",
            "Колесо мыши переключает предметы в игре и меняет масштаб карты.",
        ),
        ControlRow::AutoPadLayout => ("Автоадаптация управления","Подстраивает клавиши и подсказки пешком под схему геймпада в игре. Выключи для прямых назначений. На транспорт и выбор значков Xbox / PlayStation не влияет."),
        ControlRow::PromptStyle => (
            "Подсказки кнопок",
            "Стиль подсказок в игре. Для обновления значков потребуется перезапуск.",
        ),
        ControlRow::Bind(i) => {
            let m = mnk::CONTROLS[i];
            ru::binding(m.key).unwrap_or((m.label, m.about))
        }
        ControlRow::ResetDefaults => ("Сбросить управление", "Вернуть исходные назначения Vodka."),
    }
}

// These choices have an explicit upstream default. Render that choice once,
 // leaving the saved "default" intact until the player makes a change.
fn compact_setting(key: &str) -> bool {
    matches!(key, "anti_lag" | "shadow_smoothing" | "first_person" | "raw_reflections" | "first_person_key" | "perf_overlay" | "frame_pacing" | "panel_key" | "texture_sharpness" | "anisotropic_filtering"
        | "full_reflections" | "color_filter" | "neural_rendering_passes" | "neural_rendering_style"
        | "neural_rendering_strength" | "neural_rendering_detail" | "neural_rendering_local_tone"
        | "neural_rendering_skin_detail" | "neural_rendering_auto_mask" | "neural_rendering_preset")
}

fn compact_value(key: &str, raw: &str, en: bool) -> String {
    if key == "first_person" {
        match raw {
            "on" | "1" => return if en { "Everywhere" } else { "Везде" }.into(),
            "vehicles" | "2" => return if en { "In vehicles" } else { "Только в транспорте" }.into(),
            "0" => return if en { "Off" } else { "Выкл." }.into(),
            _ => {}
        }
    }
    if key=="perf_overlay" && raw=="simple" {return if en {"Simple"}else{"Компактный"}.into()}
    if key=="perf_overlay" && raw=="full" {return if en {"Full"}else{"Подробный"}.into()}
    if matches!(key,"panel_key"|"first_person_key") && raw!="off" {
        return match raw {
            "pageup"=>"Page Up".into(),"pagedown"=>"Page Down".into(),"scrolllock"=>"Scroll Lock".into(),
            "printscreen"=>"Print Screen".into(),"insert"=>"Insert".into(),"home"=>"Home".into(),
            "end"=>"End".into(),"pause"=>"Pause".into(),_=>raw.to_ascii_uppercase()
        };
    }
    let text=match raw {
        "sharp"=>("Чётко","Sharp"),"soft"=>("Мягко","Soft"),
        "natural"=>("Естественный","Natural"),"standard"=>("Стандартный","Standard"),
        "cinematic"=>("Кино","Cinematic"),"1x"=>("1×","1×"),"2x"=>("2×","2×"),"3x"=>("3×","3×"),
        _=>return if en { english_value(raw) } else { ru::value(raw) },
    };
    (if en { text.1 } else { text.0 }).to_owned()
}

fn english_value(text: &str) -> String {
    match text {
        "off" => "Off".into(), "on" => "On".into(), "keys" => "Keyboard".into(),
        "playstation" => "PlayStation".into(), "xbox" => "Xbox".into(),
        "nis"=>"NIS".into(), "rcas"=>"RCAS".into(), "cas"=>"CAS".into(),
        "dlss" => "DLSS".into(), "fsr" => "FSR".into(), "xess" => "XeSS".into(),
        "title" => "Game default".into(), "default" | "auto" => "Auto".into(),
        "Game Default (TAAU)" => "Off (TAAU)".into(),
        _ => clean(text).replace("default (","Auto (").replace("title (","Game ("),
    }
}

fn snapshot(s: &State) -> String {
    use std::fmt::Write as _;
    let mut out = format!("BEGIN\t{}\n", hotkey());
    experiments::rows(&mut out,true);
    for (i, opt) in s.opts.iter().enumerate() {
        let def = opt.def;
        if local_design(def.key) || def.key=="menu_key" || def.key.starts_with("controller_remap_") {continue}
        if def.target==Target::FrameWarp {
            let missing=larp_gpu::framewarp::latewarp_dll_path().is_none();
            if missing && opt.wanted!=Some(1) {
                let _=writeln!(out,"ROW\t6\tg{i}\tframe_warp\tfixed\tReflex 2 Frame Warp\t0\t0=Нет библиотеки\tНужен nvngx_latewarp.dll. В VODKA открой «Система → Компоненты» и установи NVIDIA Reflex 2 Frame Warp.\tReflex 2 Frame Warp\t0=Missing library\tInstall NVIDIA Reflex 2 Frame Warp from System → Get Runtimes in VODKA.");
            }else{
                let selected=1+usize::from(opt.wanted==Some(1));
                let _=writeln!(out,"ROW\t6\tg{i}\tframe_warp\tswitch\tReflex 2 Frame Warp\t{selected}\t1=Выкл.|2=Вкл.\tДля RTX с активным масштабированием. Работает отдельно или с генерацией DLSS. Генерация FSR и XeSS несовместима.\tReflex 2 Frame Warp\t1=Off|2=On\tRequires RTX and an active upscaler. Works alone or with DLSS frame generation. Incompatible with FSR and XeSS generation.");
            }
            continue;
        }
        if def.target==Target::FrameWarpReach {
            if opt.env.is_none(){
                let selected=if opt.wanted.is_none(){3}else{index(opt.wanted)};
                let _=writeln!(out,"ROW\t6\tg{i}\tframe_warp_reach\tchoice\tДальность Frame Warp\t{selected}\t1=1,0°|2=1,5°|3=1,9°|4=2,5°|5=3,0°|6=4,0°\tПредел поворота кадра. Выше 1,9° возможно размытие по краям.\tFrame Warp reach\t1=1.0°|2=1.5°|3=1.9°|4=2.5°|5=3.0°|6=4.0°\tMaximum frame rotation. Above 1.9° edges may smear.");
            }else{
                let value=clean(&opt.env.as_ref().unwrap().0);
                let _=writeln!(out,"ROW\t6\tg{i}\tframe_warp_reach\tfixed\tДальность Frame Warp\t0\t0={value}\tЗадано при запуске.\tFrame Warp reach\t0={value}\tSet at launch.");
            }
            experiments::rows(&mut out,false);
            continue;
        }
        if def.target==Target::RainFix {
            let selected=index(opt.wanted);
            let _=writeln!(out,"ROW\t6\tg{i}\train_fix\tchoice\tИсправление дождя\t{selected}\t0=Как в лаунчере|1=Выкл.|2=Вкл.\t«Как в лаунчере» сохраняет выбор, сделанный перед запуском. Остальные варианты действуют сразу вне миссий и роликов.\tRain fix\t0=Launcher|1=Off|2=On\tLauncher follows the pre-launch setting. Overrides apply immediately outside missions and cutscenes.");
            continue;
        }
        if matches!(def.key,"left_stick_curve"|"right_stick_curve") && opt.env.is_none(){
            let (title,help)=ru::setting(def.key).unwrap();
            let _=writeln!(out,"ROW\t5\tg{i}\t{}\tchoice\t{title}\t{}\t0=Авто|1=Линейный|2=Квадратичный\t{help}\t{}\t0=Auto|1=Linear|2=Quadratic\t{}",def.key,index(opt.wanted),def.label,def.about);
            continue;
        }
        let (title, help) = desktop_pad::words(def.key).or_else(||ru::setting(def.key)).unwrap_or((def.label, def.about));
        if def.target==Target::PerfAlerts && opt.env.is_none(){
            let selected=index(opt.wanted).max(1);
            let _=writeln!(out,"ROW\t0\tg{i}\tperf_alerts\tchoice\t{title}\t{selected}\t1=Авто|2=Всегда|3=Выкл.\t{help}\tPerformance alerts\t1=Auto|2=Always|3=Off\tAuto warns about sustained problems. F11 dismisses alerts for this session or toggles the Always bar. The full F9 panel still shows the diagnosis.");
            continue;
        }
        if matches!(def.target,Target::NeuralRendering | Target::NeuralRenderingScale) && opt.env.is_none(){
            // The first explicit values are the upstream defaults. Keep the
            // native indices, including for previously saved "default".
            let (kind,ru_values,en_values,en_label,en_help)=if def.target==Target::NeuralRendering {
                ("switch","1=Выкл.|2=Вкл.","1=Off|2=On","DLSS 5 Neural Rendering",
                    "RTX 50 uses NVIDIA NGX. RTX 20/30/40 use openNR, driver 610.88 or newer. Requires DLSS, FSR or XeSS upscaling. May reduce FPS and increase VRAM use.")
            }else{
                ("choice","1=100%|2=75%|3=50%|4=25%","1=100%|2=75%|3=50%|4=25%","DLSS 5 model resolution",
                    "Lower scales reduce GPU work and detail. Display resolution stays the same.")
            };
            let selected=index(opt.wanted).max(1);
            let _=writeln!(out,"ROW\t2\tg{i}\t{}\t{kind}\t{title}\t{selected}\t{ru_values}\t{help}\t{en_label}\t{en_values}\t{en_help}",def.key);
            continue;
        }
        let mut choices = Vec::new();
        let mut english = Vec::new();
        let mut selected = index(opt.wanted);
        let held = opt.held();
        let locked = held.is_some() || opt.env.is_some() || def.at_launch() || def.ini_only();
        let note = if held.is_some() {
            "Отключи отражения без фильтра и перезапусти игру, чтобы изменить этот параметр.".to_owned()
        } else if def.ini_only() {
            "Эту настройку можно изменить только в файле настроек игры.".to_owned()
        } else if locked {
            "Задано при запуске. Меняется в лаунчере.".to_owned()
        } else {
            ru::effect(opt.when(s.live))
        };
        if locked {
            let display = if def.target==Target::PerfOverlay {
                def.choices[larp_gpu::overlay::perf::size() as usize].text.to_owned()
            } else if held.is_some() {
                if def.target==Target::Upscaler {"DLSS".to_owned()} else {"on".to_owned()}
            } else { opt
                .env
                .as_ref()
                .map(|(value, _)| value.clone())
                .unwrap_or_else(|| opt.text(opt.running)) };
            choices.push(format!("0={}", clean(&compact_value(def.key,&display,false))));
            english.push(format!("0={}", clean(&compact_value(def.key,&display,true))));
            selected = 0;
        } else if def.key.starts_with("controller_") {
            for n in 0..=def.choices.len() {
                let raw=opt.text(pick(n));
                choices.push(format!("{n}={}",clean(&desktop_pad::value(&raw,false))));
                english.push(format!("{n}={}",clean(&desktop_pad::value(&raw,true))));
            }
        } else if compact_setting(def.key) {
            let default = def.layer_default();
            selected = 1 + opt.wanted.or_else(|| def.choices.iter().position(|c| Some(c.text)==default)).unwrap_or(0);
            if def.target==Target::PerfOverlay {
                selected=1+larp_gpu::overlay::perf::size() as usize;
            }
            if def.key == "panel_key" && larp_gpu::path_tracing::there() {
                selected = 1 + def.choices.iter().position(|c| crate::modules::gameinput::is_perf_key(c.value as u8))
                    .unwrap_or(selected - 1);
            }
            for (i,c) in def.choices.iter().enumerate() {
                if def.key == "panel_key" && crate::modules::gameinput::path_tracing_key(c.value as u8) {
                    continue;
                }
                choices.push(format!("{}={}", i+1, compact_value(def.key,c.text,false)));
                english.push(format!("{}={}", i+1, compact_value(def.key,c.text,true)));
            }
        } else {
            for n in 0..=def.choices.len() {
                if hidden(def, n) && n != selected {
                    continue;
                }
                let raw = opt.text(pick(n));
                english.push(format!("{n}={}",english_value(&raw)));
                let name = if raw == "Game Default (TAAU)" {
                    "Выкл. (TAAU)".to_owned()
                } else {
                    ru::value(&raw)
                };
                choices.push(format!("{n}={}", clean(&name)));
            }
        }
        let kind = if !locked && def.key=="display_mode" {
            choices.push("3=Полный экран".into());
            english.push("3=Fullscreen".into());
            if exclusive::requested(){selected=3}
            "display"
        } else if locked {
            "fixed"
        } else if def.key == "frame_generation" {
            "steps"
        } else if def.choices.len() == 2
            && def.choices[0].text == "off"
            && def.choices[1].text == "on"
        {
            "switch"
        } else if matches!(
            def.key,
            "hdr_peak_brightness" | "hdr_black_level" | "hdr_brightness" | "hdr_paper_white"
                | "upscaler_sharpening"
                | "first_person_fov"
                | "panel_scale"
                | "left_stick_sensitivity" | "right_stick_sensitivity"
                | "gamma"
                | "crowd_density"
                | "traffic_density"
                | "draw_scale"
                | "motion_blur_scale"
                | "manual_mip_bias"
        ) {
            "slider"
        } else {
            "choice"
        };
        let status = if locked { String::new() } else { super::super::ours_status(def) };
        let effect = if let Some(reason)=held {reason}
            else if def.ini_only() {"Edit this option in the game settings file."}
            else if locked {"Set at launch."}
            else {match opt.when(s.live) {
                When::Now => "Applies immediately.",
                When::Reset => "Applies after a frame reset.",
                When::Start(_) => "Restart required.",
            }};
        let english_help = if def.target == Target::AntiLag && !status.is_empty() {
            format!("{} {effect} {status}", def.about)
        } else {
            format!("{} {effect}", def.about)
        };
        let detail = if locked {
            format!("{note} {help}")
        } else {
            format!("{help} {note} {}", ru::status(status))
        };
        let _ = writeln!(
            out,
            "ROW\t{}\tg{i}\t{}\t{kind}\t{}\t{selected}\t{}\t{}\t{}\t{}\t{}",
            category(def.key),
            def.key,
            clean(title),
            choices.join("|"),
            clean(&detail), clean(def.label), english.join("|"),clean(&english_help)
        );
    }
    desktop_pad::choices(s,&mut out);
    for (i, row) in keyboard_rows().into_iter().enumerate() {
        if matches!(row, ControlRow::ResetDefaults) {
            continue;
        }
        let (title, help) = control_info(row);
        let (kind, selected, choices) = if row==ControlRow::GasRamp {
            ("choice",control_current_idx(row),"0=Выкл.|1=300 мс|2=500 мс|3=700 мс|4=1000 мс|5=1500 мс".to_owned())
        } else if let ControlRow::Bind(n) = row {
            let key = mnk::CONTROLS[n].key;
            (
                "bind",
                0,
                format!("0={}", clean(&ru::value(&mnk::format_binding(key)))),
            )
        } else {
            let n = control_choice_count(row);
            let choices = (0..n)
                .map(|k| format!("{k}={}", clean(&ru::value(&control_choice_text(row, k)))))
                .collect::<Vec<_>>()
                .join("|");
            (
                if n == 2 {
                    "switch"
                } else if n > 6 {
                    "slider"
                } else {
                    "choice"
                },
                control_current_idx(row),
                choices,
            )
        };
        let (en_title,en_help)=controls::words(row);
        let en_choices=if row==ControlRow::GasRamp {
            "0=Off|1=300 ms|2=500 ms|3=700 ms|4=1000 ms|5=1500 ms".to_owned()
        }else if let ControlRow::Bind(n)=row {
            format!("0={}", clean(&mnk::format_binding(mnk::CONTROLS[n].key)))
        }else{
            (0..control_choice_count(row)).map(|k|format!("{k}={}",english_value(&control_choice_text(row,k))))
                .collect::<Vec<_>>().join("|")
        };
        let (kind,help,en_help)=if !mnk::enabled() {
            ("fixed","Ввод с клавиатуры и мыши выключен в лаунчере.","Keyboard and mouse are disabled in the launcher.")
        } else if controls::fixed(row).is_some() {
            ("fixed","Задано при запуске.","Set at launch.")
        }else{(kind,help,en_help)};
        let _ = writeln!(
            out,
            "ROW\t5\tc{i}\tcontrol{i}\t{kind}\t{}\t{selected}\t{choices}\t{}\t{}\t{en_choices}\t{}",
            clean(title),
            clean(help),clean(en_title),clean(en_help)
        );
    }
    presets::describe(s,&mut out);
    out.push_str("END");
    out
}

fn set(s: &mut State, id: &str, value: usize) {
    let Some(number) = id.get(1..).and_then(|n| n.parse::<usize>().ok()) else {
        return;
    };
    if id.starts_with('p'){
        if number<catalog::PAD_ACTIONS.len() && value<crate::modules::gameinput::remap::OPTIONS.len(){
            change::bind_button(s,number as u8,value);
        }
    }else if id.starts_with('x'){
        if let Err(e)=experiments::set(Some((number,value))){
            tracing::warn!(%e,"F10: experiment not saved");
            send(s,"EXPERIMENT_ERROR".into());
        }
    }else if id.starts_with('g') {
        let Some(o) = s.opts.get(number) else { return };
        if o.def.key.starts_with("controller_remap_"){return}
        if o.def.target==Target::FrameWarp && o.env.is_none(){
            if value==1 || (value==2 && larp_gpu::framewarp::latewarp_dll_path().is_some()){
                change(s,number,pick(value));
            }
            return
        }
        if o.def.key=="display_mode" && o.env.is_none() {
            if value==3 {
                if exclusive::requested(){return}
                change(s,number,Some(0));
                if s.opts[number].wanted!=Some(0){send(s,"MODE ERROR".into());return}
                larp_gpu::desktop::clear(true);
                s.menu.desktop.trial=Some(Trial::start(Instant::now()));
                exclusive::begin();
                return;
            }
            if value<=2 {
                exclusive::disable();
                change(s,number,pick(value));
                larp_gpu::ask_display_mode(s.opts[number].wanted!=Some(1));
                return;
            }
        }
        if o.env.is_none()
            && !o.def.at_launch()
            && !o.def.ini_only()
            && value <= o.def.choices.len()
            && !hidden(o.def, value)
        {
            change(s, number, pick(value));
        }
    } else if id.starts_with('c')
        && let Some(&row) = keyboard_rows().get(number)
        && mnk::enabled()
    {
        if let ControlRow::Bind(i) = row {
            s.menu.desktop.recording = Some(i);
            s.menu.desktop.wait_release = true;
        } else if value < control_choice_count(row) {
            if let Err(e)=controls::apply(row,value){send(s,format!("NOTE\t{}",clean(&e)));}
        }
    }
}

/// Only one panel should receive input. Keep confirmations and edits modal.
pub(super) fn yield_to_tracing(s: &mut State) -> bool {
    let desktop = &s.menu.desktop;
    if desktop.open {
        if desktop.recording.is_some() || desktop.trial.is_some() || desktop.naming {
            return false;
        }
        dismiss(s);
    }
    true
}

fn dismiss(s: &mut State) {
    if s.menu.desktop.trial.take().is_some(){exclusive::cancel();}
    larp_gpu::desktop::clear(true);
    send(s, "HIDE".into());
    s.menu.desktop.open = false;
    larp_gpu::overlay::pc_menu_open(false);
    s.menu.desktop.naming = false;
    s.menu.desktop.find_held = false;
    s.menu.desktop.recording = None;
    s.menu.desktop.repeat = None;
    s.menu.desktop.capture=None;
    mnk::set_external_menu(false);
    input::close(s, BACK_SOURCES | TOGGLE, Instant::now());
    mnk::set_capturing_rebind(false);
    WHEEL.store(0, Relaxed);
}

pub(super) fn refresh_overlay(s:&State){
    if s.menu.desktop.open {send(s,snapshot(s));}
}

pub(super) fn sync_edit(s:&mut State){
    if !presets::linked(){return}
    if let Err(e)=presets::autosave(s){
        tracing::warn!(%e,"F10: profile save failed");
        send(s,"SYNC_ERROR".into());
    }else{
        send(s,presets::list());
    }
}

fn record(s: &mut State, which: usize, keys: &[u8], held: u32) {
    if s.menu.desktop.wait_release {
        if held & CONFIRM == 0 {
            s.menu.desktop.wait_release = false;
            s.menu.desktop.capture=Some(Rebind{control_idx:which,wait_release:false,ignored:keys.to_vec(),pending_alt:None});
            let _ = mnk::take_rebind_mouse_vk();
            mnk::set_capturing_rebind(true);
        }
        return;
    }
    let Some(vk)=mnk::take_rebind_mouse_vk().filter(|_| which != usize::MAX).or_else(||s.menu.desktop.capture.as_mut()
        .and_then(|capture|capture.next_key(keys))) else{return};
    s.menu.desktop.capture=None;
    s.menu.desktop.recording = None;
    mnk::set_capturing_rebind(false);
    let result = if vk == 27 {
        Ok(())
    } else if crate::modules::gameinput::path_tracing_key(vk) {
        Err("F1–F3 используются трассировкой путей. / F1–F3 are used by path tracing.".into())
    } else if which == usize::MAX {
        if crate::modules::gameinput::is_perf_key(vk) {
            Err("Клавиша занята панелью FPS. / Key used by the FPS overlay.".to_owned())
        } else if vk!=F10 && mnk::uses_key(vk) {
            Err("Клавиша уже назначена действию. / Key already bound.".to_owned())
        } else if !valid_key(vk) {
            Err("Выбери букву, цифру, F1–F4, F10–F12, Insert, Home или End.".to_owned())
        } else {
            presets::set_menu_binding(s,vk).map_err(|e|e.to_string())
        }
    } else if crate::modules::gameinput::is_perf_key(vk) {
        Err("Клавиша занята панелью FPS. / Key used by the FPS overlay.".to_owned())
    } else if vk == hotkey() {
        Err("Эта клавиша открывает меню.".into())
    } else {
        controls::bind(which, (vk != 46).then_some(vk))
    };
    s.menu.desktop.wait_release = true;
    send(s, snapshot(s));
    if result.is_ok() && vk!=27 {sync_edit(s);}
    if let Err(e) = result {
        send(s, format!("NOTE\t{}", clean(&e)));
    }
}

struct Trial {started:Instant,shown:Option<Instant>,last:u8}
#[derive(Debug,PartialEq)]
enum Decision { Wait, Count(u8), Keep, Revert }
impl Trial {
    fn start(now:Instant)->Self {Self{started:now,shown:None,last:0}}
    fn step(&mut self, now:Instant, visible:bool, yes:bool, no:bool)->Decision {
        if no {return Decision::Revert}
        if self.shown.is_none(){
            if now.duration_since(self.started)>=Duration::from_secs(5){return Decision::Revert}
            if !visible{return Decision::Wait}
            self.shown=Some(now);
            self.last=15;
            return Decision::Count(15);
        }
        let elapsed=now.duration_since(self.shown.unwrap()).as_secs();
        if !visible || elapsed>=15{return Decision::Revert}
        if yes{return Decision::Keep}
        let n=15-elapsed as u8;
        if self.last==n{return Decision::Wait}
        self.last=n;
        Decision::Count(n)
    }
}
#[test]
fn exclusive_trial_requires_visible_confirmation_and_expires(){
    let t=Instant::now();
    let mut trial=Trial::start(t);
    assert_eq!(trial.step(t,false,true,false),Decision::Wait);
    assert_eq!(trial.step(t+Duration::from_secs(5),false,true,false),Decision::Revert);
    let mut trial=Trial::start(t);
    assert_eq!(trial.step(t,true,true,false),Decision::Count(15));
    assert_eq!(trial.step(t+Duration::from_secs(14),true,false,false),Decision::Count(1));
    assert_eq!(trial.step(t+Duration::from_secs(15),true,true,false),Decision::Revert);
    let mut trial=Trial::start(t);
    trial.step(t,true,false,false);
    assert_eq!(trial.step(t,true,true,true),Decision::Revert);
    assert_eq!(trial.step(t,false,true,false),Decision::Revert);
    assert_eq!(trial.step(t,true,true,false),Decision::Keep);
}

pub(super) fn poll(s: &mut State, held: u32, pressed: u32, keys: &[u8]) -> Option<bool> {
    if s.menu.desktop.fallback || s.menu.open || (cfg!(test) && std::env::var_os("VODKA_DESKTOP_TEST").is_none()) {
        return None;
    }

    let mut updated=false;
    if presets::linked() && s.menu.desktop.trial.is_none() && s.menu.desktop.recording.is_none()
        && (pressed & TOGGLE!=0 || s.menu.desktop.sync_checked.is_none_or(|t|t.elapsed()>=Duration::from_secs(1))) {
        s.menu.desktop.sync_checked=Some(Instant::now());
        match presets::read_live(s) {
            Ok(changed)=>updated=changed,
            Err(e)=>tracing::warn!(%e,"F10: could not refresh launcher settings"),
        }
        let revision=mnk::bindings_revision();
        if s.menu.desktop.seen_bindings!=revision {
            s.menu.desktop.seen_bindings=revision;
            updated=true;
        }
        if updated && s.menu.desktop.open {send(s,presets::list());}
    }
    if !s.menu.desktop.open {
        if pressed & TOGGLE == 0 {
            return None;
        }
        if s.menu.desktop.channel.is_none() {
            if cfg!(test) && std::env::var_os("VODKA_DESKTOP_TEST").is_none() {
                return None;
            }
            match start() {
                Ok(channel) => s.menu.desktop.channel = Some(channel),
                Err(e) => {
                    tracing::warn!("F10 panel unavailable: {e}");
                    s.menu.desktop.fallback = true;
                    return None;
                }
            }
        }
        s.menu.desktop.open = true;
        mnk::set_external_menu(true);
        larp_gpu::overlay::pc_menu_open(true);
        s.menu.desktop.wait_release = false;
        s.menu.swallow = None;
        WHEEL.store(0, Relaxed);
        s.menu.desktop.inframe=exclusive::active();
        s.menu.desktop.no_panel_since=None;
        send(s,format!("INFRAME {}",u8::from(s.menu.desktop.inframe)));
        send(s, snapshot(s));
        send(s, presets::list());
        update_nr(s,true);
        send(s,format!("SYNC\t{}",u8::from(presets::linked())));
        send(s, "SHOW".into());
        return Some(true);
    }
    let mut changed = updated;
    let mut confirm=pressed&CONFIRM!=0;
    let mut cancel=pressed&(BACK|TOGGLE)!=0;
    let mut started=false;
    for _ in 0..32 {
        let line = match s.menu.desktop.channel.as_ref()?.receive.try_recv() {
            Ok(line) => line,
            Err(TryRecvError::Empty) => break,
            Err(TryRecvError::Disconnected) => {
                larp_gpu::overlay::pc_menu_open(false);
                dismiss(s);
                s.menu.desktop.channel = None;
                s.menu.desktop.fallback = true;
                s.menu.open = true;
                s.menu.held = held;
                pointer::set_open(true);
                view::refresh(s,Instant::now(),true);
                return Some(true);
            }
        };
        let mut words = line.split_ascii_whitespace();
        if s.menu.desktop.trial.is_some(){
            match line.as_str(){
                "KEEP"=>confirm=true,
                "REVERT"|"CLOSE"=>cancel=true,
                _=>{}
            }
            continue;
        }
        match words.next() {
            Some("NAMING") => {
                s.menu.desktop.naming = words.next()==Some("1");
                s.menu.desktop.previous_keys=keys.to_vec();
            }
            Some("PRESET") => {
                let mut fields=line.splitn(3,'\t');
                let _=fields.next();
                if let (Some(action),Some(name))=(fields.next(),fields.next()){
                    match presets::command(s,action,name) {
                        Ok(note)=>{
                            s.menu.desktop.naming=false;
                            send(s,presets::list());
                            send(s,format!("SAVED\t{}",clean(&note)));
                            changed=true;
                        }
                        Err(e)=>{
                            if action=="PICK"{send(s,snapshot(s));}
                            send(s,format!("PRESET_ERROR\t{}",clean(&e.to_string())));
                        }
                    }
                }
            }
            Some("CLOSE") => {
                dismiss(s);
                return Some(true);
            }
            Some("KEY") => {
                s.menu.desktop.recording = Some(usize::MAX);
                s.menu.desktop.wait_release = true;
            }
            Some("DEFAULTKEY") => {
                match presets::set_menu_binding(s,F10) {
                    Ok(()) => sync_edit(s),
                    Err(e) => send(s,format!("NOTE\t{}", clean(&e.to_string()))),
                }
                changed = true;
            }
            Some("MOUSE") => {
                if let Some(which) = s.menu.desktop.recording
                    && which < mnk::CONTROLS.len()
                    && let Some(vk @ (1 | 2 | 4 | 5 | 6)) =
                        words.next().and_then(|v| v.parse::<u8>().ok())
                {
                    s.menu.desktop.wait_release = false;
                    record(s, which, &[vk], held);
                }
            }
            Some("SET") => {
                if let (Some(id), Some(n)) =
                    (words.next(), words.next().and_then(|v| v.parse().ok()))
                {
                    if presets::linked(){let _=presets::read_live(s);}
                    set(s, id, n);
                    started=s.menu.desktop.trial.is_some();
                    changed = s.menu.desktop.recording.is_none();
                    let local = id.starts_with('p') || id.strip_prefix('g')
                        .and_then(|n|n.parse::<usize>().ok()).and_then(|n|s.opts.get(n))
                        .is_some_and(|o| !presets::portable(o.def));
                    if changed && !started && !local {sync_edit(s);}
                }
            }
            Some("RESET") => {
                if let Some(page) = words.next().and_then(|v| v.parse::<u8>().ok()) {
                    if page==0 && exclusive::requested(){exclusive::cancel()}
                    if page==6 && experiments::set(None).is_err(){send(s,"EXPERIMENT_ERROR".into())}
                    if page == 10 {change::reset_remaps(s);}
                    if page == 5 && mnk::enabled() {
                        if let Err(e) = mnk::reset_defaults() {
                            send(s, format!("NOTE\t{}", clean(&e)));
                        }
                    }
                    {
                        for i in 0..s.opts.len() {
                            let d = s.opts[i].def;
                            if !d.at_launch()
                                && (!d.ini_only()||d.target==Target::FrameWarp)
                                && page!=5 && !local_design(d.key) && !d.key.starts_with("controller_remap_")
                                && (if d.key.starts_with("controller_"){10}else{category(d.key)}) == page
                                && s.opts[i].env.is_none()
                                && s.opts[i].wanted.is_some()
                            {
                                change(s, i, None);
                            }
                        }
                    }
                    if page!=10 {sync_edit(s);}
                    changed = true;
                }
            }
            _ => {}
        }
    }
    let active=exclusive::active();
    if active!=s.menu.desktop.inframe {
        s.menu.desktop.inframe=active;
        s.menu.desktop.no_panel_since=None;
        if active && s.menu.desktop.trial.is_some(){send(s,"TRIAL 15".into())}
        send(s,format!("INFRAME {}",u8::from(active)));
        changed=true;
    }
    if let Some(trial)=s.menu.desktop.trial.as_mut(){
        let decision=trial.step(Instant::now(),exclusive::ready()&&larp_gpu::desktop::drawn(),
            confirm&&!started,cancel||!exclusive::requested());
        match decision {
            Decision::Wait=>{},
            Decision::Count(n)=>send(s,format!("TRIAL {n}")),
            Decision::Keep|Decision::Revert=>{
                let keep=decision==Decision::Keep&&exclusive::confirm();
                if !keep {exclusive::cancel()}
                s.menu.desktop.trial=None;
                s.menu.desktop.wait_release=true;
                sync_edit(s);
                send(s,"TRIAL 0".into());
                send(s,snapshot(s));
                if exclusive::failed()||decision==Decision::Keep&&!keep{send(s,"MODE ERROR".into())}
            }
        }
        return Some(true);
    }
    if active&&!larp_gpu::desktop::drawn(){
        if s.menu.desktop.no_panel_since.get_or_insert_with(Instant::now).elapsed()>=Duration::from_secs(4){
            exclusive::cancel();send(s,"MODE ERROR".into());
        }
    }else{s.menu.desktop.no_panel_since=None;}
    if exclusive::failed(){send(s,"MODE ERROR".into());changed=true;}
    if changed {
        send(s, snapshot(s));
    }
    update_nr(s,changed);
    if pressed & TOGGLE != 0 && s.menu.desktop.recording.is_some() && s.menu.desktop.recording!=Some(usize::MAX) {
        dismiss(s);
        return Some(true);
    }
    if s.menu.desktop.recording.is_some() && pressed & BACK != 0 {
        s.menu.desktop.capture=None;
        s.menu.desktop.recording = None;
        s.menu.desktop.wait_release = true;
        mnk::set_capturing_rebind(false);
        send(s, snapshot(s));
        return Some(true);
    }
    if let Some(i) = s.menu.desktop.recording {
        record(s, i, keys, held);
        return Some(true);
    }
    if s.menu.desktop.wait_release && pressed & TOGGLE == 0 {
        if held & (CONFIRM | BACK_SOURCES | TOGGLE) == 0 {
            s.menu.desktop.wait_release = false;
        }
        return Some(true);
    }
    let ctrl = keys.iter().any(|k| matches!(k, 17 | 162 | 163));
    let find = ctrl && keys.contains(&b'F');
    if find && !s.menu.desktop.find_held {
        send(s, "FIND".into());
    }
    s.menu.desktop.find_held = find;
    if s.menu.desktop.naming {
        let shift = keys.iter().any(|k|matches!(k,16|160|161));
        for &vk in keys {
            if !ctrl && matches!(vk,8|32|48..=57|65..=90|96..=105|186..=192|219..=222)
                && !s.menu.desktop.previous_keys.contains(&vk) {
                send(s,format!("TYPE\t{vk}\t{}",u8::from(shift)));
            }
        }
        s.menu.desktop.previous_keys.clear();
        s.menu.desktop.previous_keys.extend_from_slice(keys);
    }
    let shortcut=hotkey();
    let typing=s.menu.desktop.naming && keys.contains(&shortcut)
        && matches!(shortcut,48..=57|65..=90|0xc0);
    if pressed & TOGGLE != 0 && !typing {
        dismiss(s);
        return Some(true);
    }
    let now = Instant::now();
    let mut act = pressed;
    let dir = held & DIRECTIONS;
    if pressed & DIRECTIONS != 0 {
        s.menu.desktop.repeat = Some((dir & dir.wrapping_neg(), now + REPEAT_AFTER));
    } else if let Some((button, deadline)) = s.menu.desktop.repeat {
        if held & button == 0 {
            s.menu.desktop.repeat = None;
        } else if now >= deadline {
            act |= button;
            s.menu.desktop.repeat = Some((button, now + REPEAT_EVERY));
        }
    }
    let wheel = WHEEL.swap(0, Relaxed);
    if wheel != 0 {
        send(s, format!("WHEEL\t{wheel}"));
    }
    if act != 0 {
        use crate::modules::gameinput::{LastInput, last_input};
        let pad = keys.is_empty()
            && matches!(
                last_input(),
                Some(LastInput::Pad | LastInput::PlayStationPad)
            );
        send(s, format!("INPUT\t{act}\t{}", u8::from(pad)));
    }
    Some(true)
}

// Use the last frame evaluated by the driver. This never loads or probes a DLL.
fn update_nr(s:&mut State,force:bool){
    if !force && s.menu.desktop.nr_checked.is_some_and(|t|t.elapsed()<Duration::from_millis(450)){return}
    s.menu.desktop.nr_checked=Some(Instant::now());
    send(s,larp_gpu::overlay::advisor::pc_stats());
    s.menu.frame_gen=larp_gpu::dlssfg::live();
    let fg=framegen::desktop_packet(s);
    if force || s.menu.desktop.fg_status!=fg{
        send(s,fg.clone());
        s.menu.desktop.fg_status=fg;
    }
    let status=clean(&larp_gpu::dlss::nr::status());
    if force || status!=s.menu.desktop.nr_status{
        send(s,format!("NR\t{status}"));
        s.menu.desktop.nr_status=status;
    }
}
