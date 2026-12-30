use super::{
    catalog::{Id, Kind},
    controller, controls,
    menu::{Is, Leaf},
    settings,
};
use Id as ControlRow;
use hustler_input::{mnk, remap};
use larp_game::settings::When;
use larp_overlay::PerfView;
use std::fmt::Write as _;
#[allow(dead_code)]
#[path = "../../../../../crates/larp-hle/src/settings/menu/ru.rs"]
mod ru;
fn clean(v: &str) -> String {
    v.replace(['\r', '\n', '\t', '|'], " ")
}
// Reuse Legacy's catalogue, gamepad labels and graph encoding.
fn control_choice_text(row: ControlRow, idx: usize) -> String {
    use larp_overlay::settings::Control;
    match row {
        Id::SprintMode => mnk::SprintMode::ALL[idx].as_str().to_owned(),
        Id::PromptStyle => mnk::PromptMode::ALL[idx].as_str().to_owned(),
        Id::VehicleAutoCenter => ["off", "auto (1.5s)", "on"][idx].to_owned(),
        _ => match controls::control(row, Some(idx), false) {
            Control::Slider { value, .. } | Control::Stepper { value, .. } => value,
            Control::Switch(on) => if on { "on" } else { "off" }.into(),
            _ => String::new(),
        },
    }
}

fn category(key: &str) -> u8 {
    if key.starts_with("controller_") {
        return 5;
    }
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
        "resolution"
        | "display_mode"
        | "hdr"
        | "frame_rate"
        | "gamma"
        | "sync_interval"
        | "desired_fps"
        | "hdr_peak_brightness"
        | "hdr_black_level"
        | "hdr_brightness"
        | "hdr_paper_white"
        | "perf_alerts" => 0,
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
        "global_illumination_quality" | "lighting_quality" | "reflection_quality" | "mirror_quality" => 3,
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
        ControlRow::InvertY => ("Инверсия по вертикали", "Меняет направление движения камеры по вертикали."),
        ControlRow::SprintMode => ("Режим бега", "Способ имитации бега при удержании назначенной клавиши."),
        ControlRow::KeyboardDriving => (
            "Вождение с клавиатуры",
            "Газ, тормоз и ручник в транспорте. F5 временно включает пеший режим.",
        ),
        ControlRow::VehicleAutoCenter => ("Возврат камеры", "Камера автоматически поворачивается вслед за транспортом."),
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
        ControlRow::AutoPadLayout => (
            "Автоадаптация управления",
            "Подстраивает клавиши и подсказки пешком под схему геймпада в игре. Выключи для прямых назначений. На транспорт и выбор значков Xbox / PlayStation не влияет.",
        ),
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
fn compact_value(key: &str, raw: &str, en: bool) -> String {
    if key == "first_person" {
        match raw {
            "on" | "1" => return if en { "Everywhere" } else { "Везде" }.into(),
            "vehicles" | "2" => {
                return if en {
                    "In vehicles"
                } else {
                    "Только в транспорте"
                }
                .into();
            }
            "0" => return if en { "Off" } else { "Выкл." }.into(),
            _ => {}
        }
    }
    if key == "perf_overlay" && raw == "simple" {
        return if en { "Simple" } else { "Компактный" }.into();
    }
    if key == "perf_overlay" && raw == "full" {
        return if en { "Full" } else { "Подробный" }.into();
    }
    if matches!(key, "panel_key" | "first_person_key") && raw != "off" {
        return match raw {
            "pageup" => "Page Up".into(),
            "pagedown" => "Page Down".into(),
            "scrolllock" => "Scroll Lock".into(),
            "printscreen" => "Print Screen".into(),
            "insert" => "Insert".into(),
            "home" => "Home".into(),
            "end" => "End".into(),
            "pause" => "Pause".into(),
            _ => raw.to_ascii_uppercase(),
        };
    }
    let text = match raw {
        "sharp" => ("Чётко", "Sharp"),
        "soft" => ("Мягко", "Soft"),
        "natural" => ("Естественный", "Natural"),
        "standard" => ("Стандартный", "Standard"),
        "cinematic" => ("Кино", "Cinematic"),
        "1x" => ("1×", "1×"),
        "2x" => ("2×", "2×"),
        "3x" => ("3×", "3×"),
        _ => return if en { english_value(raw) } else { ru::value(raw) },
    };
    (if en { text.1 } else { text.0 }).to_owned()
}

fn english_value(text: &str) -> String {
    match text {
        "off" => "Off".into(),
        "on" => "On".into(),
        "keys" => "Keyboard".into(),
        "playstation" => "PlayStation".into(),
        "xbox" => "Xbox".into(),
        "nis" => "NIS".into(),
        "rcas" => "RCAS".into(),
        "cas" => "CAS".into(),
        "dlss" => "DLSS".into(),
        "fsr" => "FSR".into(),
        "xess" => "XeSS".into(),
        "title" => "Game default".into(),
        "default" | "auto" => "Auto".into(),
        "Game Default (TAAU)" => "Off (TAAU)".into(),
        _ => clean(text).replace("default (", "Auto (").replace("title (", "Game ("),
    }
}

const ACTIONS: &[&str] = &[
    "Бег / Подтверждение",
    "Прыжок / Подъём",
    "Присесть",
    "Взгляд назад",
    "Сесть в транспорт",
    "Взаимодействие",
    "Действие слева",
    "Огонь",
    "Прицел",
    "Перезарядка / Отмена",
    "Колесо оружия",
    "Укрытие",
    "Газ",
    "Тормоз",
    "Ручной тормоз",
    "Гудок",
    "Стрельба из машины",
    "Колесо оружия",
    "Взгляд назад",
    "Радио",
    "Фары",
    "Выйти из транспорта",
    "Тяга",
    "Рыскание влево",
    "Рыскание вправо",
    "Огонь",
    "Шасси",
    "Покинуть самолёт",
    "Поднять дрон",
    "Опустить дрон",
    "Газ",
    "Тормоз",
    "Прыжок на лодке",
    "Гудок",
    "Стрельба с лодки",
    "Взгляд назад",
    "Покинуть лодку",
    "Плыть быстрее",
    "Телефон",
    "Быстрая навигация",
    "Карта",
    "Меню паузы",
];
const RU: &[&str] = &[
    "A / Крест",
    "B / Круг",
    "X / Квадрат",
    "Y / Треугольник",
    "LB / L1",
    "RB / R1",
    "LT / L2",
    "RT / R2",
    "LS / L3",
    "RS / R3",
    "Крестовина ↑",
    "Крестовина ↓",
    "Крестовина ←",
    "Крестовина →",
    "Menu / Options",
    "View / Тачпад",
];
const EN: &[&str] = &[
    "A / Cross",
    "B / Circle",
    "X / Square",
    "Y / Triangle",
    "LB / L1",
    "RB / R1",
    "LT / L2",
    "RT / R2",
    "LS / L3",
    "RS / R3",
    "D-pad Up",
    "D-pad Down",
    "D-pad Left",
    "D-pad Right",
    "Menu / Options",
    "View / Touchpad",
];
pub(super) fn words(key: &str) -> Option<(&'static str, &'static str)> {
    Some(match key {
        "controller_light_bar" => (
            "Эффект подсветки",
            "Во время погони подсветка повторяет полицейские огни. Выключи эффект, чтобы сохранить выбранный цвет.",
        ),
        "controller_light_bar_color" => ("Цвет подсветки", "Основной цвет подсветки вне погони."),
        "controller_light_bar_jason" => ("Цвет для Джейсона", "Заменяет основной цвет при игре за Джейсона."),
        "controller_light_bar_lucia" => ("Цвет для Люсии", "Заменяет основной цвет при игре за Люсию."),
        "controller_wanted_stars" => ("Звёзды розыска", "Светодиоды DualSense показывают уровень розыска."),
        "controller_speaker" => (
            "Вывод звука",
            "Звонки, GPS и полицейская рация в динамике DualSense. При подключении наушников динамик отключается.",
        ),
        "controller_speaker_volume" => ("Громкость динамика", "Громкость динамика DualSense от 1 до 10."),
        "controller_mute_button" => (
            "Кнопка отключения звука",
            "Кнопка отключения звука переключает динамик и основной выход.",
        ),
        "controller_speaker_phone" => ("Телефон и GPS", "Телефон и голосовая навигация через динамик DualSense."),
        "controller_cop_scanner" => ("Полицейская рация", "Полицейская рация через динамик DualSense."),
        "controller_connection" => (
            "Подключение",
            "В режиме «Авто» используется кабель при наличии, иначе Bluetooth.",
        ),
        "controller_vibration_strength" => (
            "Сила вибрации",
            "Сила вибрации DualSense. Убедись, что вибрация включена в самой игре.",
        ),
        "controller_haptics_boost" => ("Усиление отдачи", "Усиление тактильной отдачи DualSense по USB и Bluetooth."),
        "controller_trigger_strength" => (
            "Усилие курков",
            "Общая сила сопротивления курков DualSense. Стандартное значение — 10.",
        ),
        "controller_trigger_aim" => ("Прицеливание", "Сопротивление L2 во время прицеливания."),
        "controller_trigger_shoot" => ("Стрельба", "Сопротивление R2 при стрельбе."),
        "controller_trigger_brake" => ("Торможение", "Сопротивление L2 при торможении."),
        "controller_trigger_gas" => ("Газ", "Сопротивление R2 при разгоне."),
        "controller_trigger_stiffness" => ("Постоянное сопротивление", "Постоянное сопротивление курков на DualSense."),
        "controller_touchpad" => ("Сенсорная панель", "Сенсорная панель для карты и жестов вне карты."),
        "controller_touchpad_sensitivity" => (
            "Чувствительность",
            "Скорость перемещения и масштаба карты, чувствительность к жестам.",
        ),
        "controller_touchpad_invert" => ("Инверсия карты", "Изменяет направление перемещения карты вслед за пальцем."),
        "controller_swipe_up" => ("Свайп вверх", "Назначение жеста на сенсорной панели вне карты."),
        "controller_swipe_down" => ("Свайп вниз", "Назначение жеста на сенсорной панели вне карты."),
        "controller_swipe_left" => ("Свайп влево", "Назначение жеста на сенсорной панели вне карты."),
        "controller_swipe_right" => ("Свайп вправо", "Назначение жеста на сенсорной панели вне карты."),
        "controller_swipe_up_hold" => (
            "Свайп вверх с удержанием",
            "Кнопка удерживается, пока палец остаётся на панели после жеста.",
        ),
        "controller_swipe_down_hold" => (
            "Свайп вниз с удержанием",
            "Кнопка удерживается, пока палец остаётся на панели после жеста.",
        ),
        "controller_swipe_left_hold" => (
            "Свайп влево с удержанием",
            "Кнопка удерживается, пока палец остаётся на панели после жеста.",
        ),
        "controller_swipe_right_hold" => (
            "Свайп вправо с удержанием",
            "Кнопка удерживается, пока палец остаётся на панели после жеста.",
        ),
        "controller_edge_left_paddle" => (
            "Левый лепесток",
            "Дополнительная кнопка DualSense Edge. Работа на устройстве требует проверки.",
        ),
        "controller_edge_right_paddle" => (
            "Правый лепесток",
            "Дополнительная кнопка DualSense Edge. Работа на устройстве требует проверки.",
        ),
        "controller_edge_left_fn" => (
            "Левая Fn",
            "Дополнительная кнопка DualSense Edge. Работа на устройстве требует проверки.",
        ),
        "controller_edge_right_fn" => (
            "Правая Fn",
            "Дополнительная кнопка DualSense Edge. Работа на устройстве требует проверки.",
        ),
        _ => return None,
    })
}

pub(super) fn value(raw: &str, en: bool) -> String {
    if let Some(inner) = raw.strip_prefix("default (").and_then(|v| v.strip_suffix(')')) {
        if inner == "auto" {
            return if en {
                "Default".into()
            } else {
                "По умолчанию".into()
            };
        }
        return format!("{} ({})", if en { "Auto" } else { "Авто" }, value(inner, en));
    }
    if en {
        return match raw {
            "usb" => "USB",
            "bluetooth" => "Bluetooth",
            "off" => "Off",
            "on" => "On",
            "auto" => "Auto",
            "both" => "Both",
            other => other,
        }
        .to_owned();
    }
    match raw {
        "blue" => "Синий",
        "red" => "Красный",
        "amber" => "Янтарный",
        "magenta" => "Пурпурный",
        "green" => "Зелёный",
        "purple" => "Фиолетовый",
        "white" => "Белый",
        "on" => "Вкл.",
        "off" => "Выкл.",
        "auto" => "Авто",
        "both" => "Оба",
        "map" => "Карта",
        "swipes" => "Жесты",
        "map and swipes" => "Карта и жесты",
        "low" => "Низкое",
        "medium" => "Среднее",
        "high" => "Высокое",
        "max" => "Макс.",
        "controller speaker" => "Динамик",
        "controller's own" => "Цвет геймпада",
        "light bar color" => "Основной цвет",
        "Match trigger strength" => "Общее усилие",
        "bluetooth" => "Bluetooth",
        "usb" => "USB",
        "cross" => "Крест",
        "circle" => "Круг",
        "square" => "Квадрат",
        "triangle" => "Треугольник",
        "options" => "Options",
        "touchpad click" => "Клик по панели",
        "d-pad up" => "Крестовина ↑",
        "d-pad down" => "Крестовина ↓",
        "d-pad left" => "Крестовина ←",
        "d-pad right" => "Крестовина →",
        other => other,
    }
    .to_owned()
}
fn graph(msg: &mut String, frames: &[f32]) {
    let raw: Vec<_> = frames.iter().copied().filter(|v| v.is_finite() && *v >= 0.0).collect();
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

pub(super) fn diagnosis(view: &PerfView) -> String {
    let Some(l) = &view.limiter else { return String::new() };
    let name = l.headline.to_ascii_lowercase();
    let kind = if name.contains("gpu") {
        "gpu"
    } else if name.contains("cpu") {
        "cpu"
    } else if name.contains("vram") {
        "vram"
    } else if name.contains("shader") {
        "shaders"
    } else if name.contains("cap") || name.contains("frame limit") {
        "cap"
    } else {
        return String::new();
    };
    let value = l
        .figure
        .as_deref()
        .unwrap_or("")
        .split(|c: char| !c.is_ascii_digit() && c != '.')
        .find(|s| !s.is_empty())
        .unwrap_or("");
    let tip = l.tip.as_deref().unwrap_or("").to_ascii_lowercase();
    let why = if tip.contains("neural") {
        "nr"
    } else if tip.contains("turn on frame") {
        "fg"
    } else if tip.contains("turn on") {
        "upscale"
    } else {
        ""
    };
    format!("{kind}/{value}/{why}")
}
pub(super) fn hud(mode: u8, scale: u32, size: [u32; 2], view: &PerfView) -> String {
    let [w, h] = size;
    let mut msg = format!("INFRAME 1 {w} {h}\nF9\t{mode}\t{}\tnative=1", scale.clamp(75, 200));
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
        let _ = write!(msg, "\tlimit={}", diagnosis(view));
        if let Some(gpu) = full.gpu_percent {
            let _ = write!(msg, "\tGPU={gpu:.0}%");
        }
        if let Some(cpu) = full.cpu {
            let _ = write!(msg, "\tCPU={:.0}% PC {:.0}%", cpu.own, cpu.pc);
        }
        let gb = |v: u64| v as f64 / 1073741824.0;
        if let Some(v) = &full.vram {
            let _ = write!(msg, "\tVRAM=used {:.1}\tDXGI budget={:.1}", gb(v.used), gb(v.budget));
        }
        let _ = write!(msg, "\tRAM={:.1}", gb(full.ram));
    }
    msg
}
#[derive(Debug, Clone)]
pub(super) struct Row {
    pub key: &'static str,
    pub page: u8,
    pub codes: Vec<usize>,
    pub kind: &'static str,
    pub pad: Option<(Option<usize>, usize)>,
    pub control: Option<Id>,
    pub id: String,
}
pub(super) fn snapshot(leaves: &[Leaf], mode: u8, rows: &mut Vec<Row>) -> String {
    let mut msg = format!("BEGIN\t{}\nSYNC\t1\n", mnk::menu_key());
    rows.clear();
    let mut seen = std::collections::HashSet::new();
    let layout = settings::controller::layout();
    for item in leaves.iter().flat_map(|l| &l.items) {
        let key = item.key;
        if !seen.insert(key)
            || matches!(
                key,
                "panel_position"
                    | "overlay_opacity"
                    | "menu_scale"
                    | "menu_opacity"
                    | "panel_opacity"
                    | "menu_key"
                    | "reset_pad"
                    | "ResetDefaults"
                    | "follow_pad"
            )
        {
            continue;
        }
        let mut page = if controls::has(key) || item.style.control.is_some() {
            5
        } else {
            category(key)
        };
        let mut kind = "choice";
        let mut pad = None;
        let mut selected = 0;
        let mut vals = Vec::new();
        let mut wire_key = key.to_owned();
        let mut title = item.label;
        let mut help = item.about.as_str();
        if let Some(id) = item.style.control {
            (title, help) = control_info(id)
        } else if let Some(pair) = ru::setting(key).or_else(|| words(key)) {
            (title, help) = pair
        }
        match key {
            "rain_fix" => {
                page = 4;
                title = "Исправить дождь";
                help = "Возвращает дождь в свободной игре. Миссии и ролики сохраняют свою погоду."
            }
            "Walk" => {
                page = 5;
                title = "Медленная ходьба";
                help = "Удерживай клавишу, чтобы идти медленнее."
            }
            "live_vsync" => {
                page = 0;
                title = "Вертикальная синхронизация";
                help = "Синхронизирует вывод кадров с частотой экрана. Можно выбрать долю частоты."
            }
            "texture_bias" => {
                page = 1;
                title = "Смещение детализации текстур";
                help = "Отрицательные значения повышают резкость текстур, положительные смягчают изображение."
            }
            "exposure" => {
                page = 1;
                title = "Экспозиция";
                help = "Коррекция яркости сцены."
            }
            "vram_limit" => {
                page = 0;
                title = "Лимит видеопамяти";
                help = "Ограничение видеопамяти в МиБ."
            }
            "frame_warp" => {
                page = 2;
                help = "Корректирует ракурс перед выводом кадра. Требуется RTX. Работает с генерацией DLSS или без генерации."
            }
            _ => {}
        }
        if key == "WalkScale" {
            title = "Скорость ходьбы";
            help = "Скорость движения при удержании клавиши ходьбы."
        }
        let mut add = |i: usize, ru: String, en: String| vals.push((i, clean(&ru), clean(&en)));
        let index = controller::KEYS.iter().position(|k| *k == key);
        if let Some(i) = index {
            title = ACTIONS[i];
            page = 5;
            let group = match key.split(' ').next().unwrap_or("") {
                "Foot" => "foot",
                "Drive" => "drive",
                "Boat" => "boat",
                "Fly" | "Flight" => "fly",
                "Drone" => "drone",
                _ => "shared",
            };
            wire_key = format!("pad_{group}_{i}");
            help = "Выбери кнопку Xbox или PlayStation. Занятые кнопки меняются местами.";
        }
        match &item.is {
            Is::Pad { seat, button, value, .. } => {
                let sources = remap::presses(&layout, seat.unwrap_or(0));
                let pressed: Vec<_> = sources
                    .iter()
                    .enumerate()
                    .filter(|(_, b)| **b == *button)
                    .map(|(i, _)| i)
                    .collect();
                selected = if pressed.len() == 1 && value != "Varies by seat" {
                    pressed[0]
                } else {
                    255
                };
                if selected == 255 {
                    add(255, value.clone(), value.clone())
                }
                for (i, (a, b)) in RU.iter().zip(EN).enumerate() {
                    add(i, a.to_string(), b.to_string());
                }
                pad = Some((*seat, *button));
            }
            Is::Does => continue,
            Is::Unavailable(v) => {
                kind = "fixed";
                add(0, "Недоступно".into(), v.to_string());
            }
            Is::Fixed { value: v, .. } => {
                kind = "fixed";
                add(0, ru::value(v), v.clone())
            }
            Is::Key(v) => {
                kind = "bind";
                add(0, v.clone(), v.clone());
            }
            Is::Control { id, at } => {
                selected = *at;
                let count = controls::count(*id);
                kind = match controls::control(*id, None, false) {
                    larp_overlay::settings::Control::Slider { .. } => "slider",
                    larp_overlay::settings::Control::Switch(_) => "switch",
                    _ => "choice",
                };
                for i in 0..count {
                    let text = control_choice_text(*id, i);
                    let ru = match text.as_str() {
                        "auto (1.5s)" => "Авто (1,5 с)".into(),
                        _ => ru::value(&text),
                    };
                    add(i, ru, english_value(&text))
                }
            }
            Is::One { .. } if key == "perf_overlay" => {
                selected = mode as usize;
                page = 0;
                title = "Панель FPS";
                for (i, (a, b)) in [("Выкл.", "Off"), ("Сверху", "Top"), ("Снизу", "Bottom"), ("Справа", "Right")]
                    .iter()
                    .enumerate()
                {
                    add(i, a.to_string(), b.to_string())
                }
            }
            Is::One { of, .. } | Is::Custom { of, .. } => {
                selected = match &item.is {
                    Is::One { at, .. } => *at,
                    _ => usize::MAX,
                };
                if let Is::Custom { value, .. } = &item.is {
                    add(255, value.clone(), value.clone());
                    selected = 255;
                }
                let mut codes = if item.style.order.is_empty() {
                    (0..of.len()).collect()
                } else {
                    item.style.order.clone()
                };
                if item.style.kind == Some(Kind::Switch) && item.style.on.is_some() && codes.len() >= 2 {
                    kind = "switch";
                    let on = item.style.on.unwrap();
                    let off = codes.iter().copied().find(|i| *i != 0 && *i != on);
                    if let Some(off) = off {
                        selected = if selected == on || selected == 0 && item.style.default == Some(on) {
                            on
                        } else {
                            off
                        };
                        add(off, "Выкл.".into(), "Off".into());
                        add(on, "Вкл.".into(), "On".into());
                        codes.clear();
                    }
                } else if item.style.kind == Some(Kind::Slider) {
                    kind = "slider"
                }
                if !codes.is_empty() {
                    if selected == 0 && !codes.contains(&0) {
                        selected = item.style.default.unwrap_or(0);
                    }
                    if !codes.contains(&selected) && selected < of.len() {
                        codes.insert(0, selected);
                    }
                    for i in codes {
                        let Some(text) = of.get(i) else { continue };
                        let raw = if key == "WalkScale" {
                            text.as_str()
                        } else {
                            i.checked_sub(1)
                                .and_then(|j| larp_game::settings::SETTINGS.iter().find(|d| d.key == key)?.choices.get(j))
                                .map_or(text.as_str(), |v| v.text)
                        };
                        let (a, b) = if key.starts_with("controller_") {
                            (value(raw, false), value(raw, true))
                        } else {
                            (compact_value(key, raw, false), compact_value(key, raw, true))
                        };
                        add(i, a, b)
                    }
                }
            }
        }
        if vals.is_empty() {
            continue;
        }
        if key == "panel_scale" {
            vals.retain(|(code, _, _)| *code == selected || (2..=6).contains(code));
        }
        if vals.len() == 1 && kind != "bind" || item.style.control.is_some() && !mnk::enabled() {
            kind = "fixed"
        }
        let id = format!("{}{}", if pad.is_some() { "p" } else { "n" }, wire_key.replace(' ', "_"));
        for (_, a, b) in &mut vals {
            *a = match a.as_str() {
                "5x" => "5×",
                "6x" => "6×",
                "always" => "Всегда",
                "linear" => "Линейный",
                "quadratic" => "Квадратичный",
                "auto-soft" => "Авто (мягко)",
                "sync" => "Синхронно",
                "Off" => "Выкл.",
                "Game" => "Как в игре",
                "(unbound)" => "Не назначено",
                "half" => "1/2",
                "third" => "1/3",
                "quarter" => "1/4",
                "Controller's own" => "Как на геймпаде",
                "Light bar color" => "Цвет подсветки",
                "700 ms (recommended)" => "700 мс (реком.)",
                _ => a.as_str(),
            }
            .replace(" ms", " мс");
            if b == "5x" || b == "6x" {
                *b = b.replace('x', "×");
            }
        }
        let choices = |en: bool| {
            vals.iter()
                .map(|(code, a, b)| format!("{code}={}", if en { b } else { a }))
                .collect::<Vec<_>>()
                .join("|")
        };
        let extra = if item.when == Some("Next start") {
            " После перезапуска."
        } else {
            ""
        };
        let _ = writeln!(
            msg,
            "ROW\t{page}\t{id}\t{}\t{kind}\t{}\t{selected}\t{}\t{}{extra}\t{}\t{}\t{}",
            clean(&wire_key),
            clean(title),
            choices(false),
            clean(help),
            clean(item.label),
            choices(true),
            clean(&item.about)
        );
        rows.push(Row {
            key,
            page,
            kind,
            codes: vals.into_iter().map(|v| v.0).collect(),
            pad,
            control: item.style.control,
            id,
        });
    }
    msg.push_str("END");
    msg
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Isolated settings folder only"]
    fn native_round_trip() {
        let dir = std::path::PathBuf::from(std::env::var_os("VP_NATIVE_TEST").unwrap());
        assert_eq!(std::env::var_os("LOCALAPPDATA").unwrap(), dir.as_os_str());
        let path = dir.join("settings-continued.ini");
        std::fs::write(&path, "[picture]\nframe_generation=3x\nupscaler=dlss\nperf_overlay=simple\n").unwrap();
        settings::load(path);
        let mut rows = Vec::new();
        let data = snapshot(&super::super::leaves(), 1, &mut rows);
        std::fs::write(dir.join("native.txt"), &data).unwrap();
        assert!(rows.len() > 60);
        assert!(rows.iter().filter(|r| r.kind == "bind").all(|r| r.page == 5));
        assert!(
            data.lines()
                .any(|l| l.contains("\tframe_generation\t") && l.split('\t').nth(6) == Some("3"))
        );
        for key in ["frame_generation", "perf_overlay", "upscaler"] {
            assert!(rows.iter().any(|r| r.key == key && r.kind != "fixed"), "{key}");
        }
        assert!(rows.iter().any(|r| r.pad.is_some()));
        for line in data.lines().filter(|l| l.starts_with("ROW")) {
            assert_eq!(line.split('\t').count(), 12, "{line}");
        }
        let mut desktop = super::super::desktop::Desktop::default();
        let shared = dir.join("VodkaPC-Continued");
        let presets = shared.join("presets");
        std::fs::create_dir_all(&presets).unwrap();
        std::fs::write(shared.join("sync-v1.enabled"), "1").unwrap();
        std::fs::write(presets.join("selected.txt"), "Test").unwrap();
        let profile = presets.join("p-test.vpc");
        std::fs::write(
            &profile,
            "VPC1 Test\nmenu_key=121\nframe_generation=3x\nunknown_legacy=keep\n[bindings]\n",
        )
        .unwrap();
        desktop.rows = rows;
        desktop.command("SET nframe_generation 2").unwrap();
        let saved = std::fs::read_to_string(&profile).unwrap();
        assert!(
            saved.contains("frame_generation=2x") && saved.contains("unknown_legacy=keep"),
            "{saved}"
        );
        assert!(
            std::fs::read_to_string(dir.join("settings-continued.ini"))
                .unwrap()
                .contains("2x")
        );
        desktop.command("SET nframe_generation 9999").unwrap();
        assert_eq!(std::fs::read_to_string(&profile).unwrap(), saved);
        let req = super::super::profiles::request;
        assert!(req("DELETE\tTest").is_err());
        req("NEW\tПроверка").unwrap();
        desktop.command("SET nframe_generation 3").unwrap();
        req("LOAD\tTest").unwrap();
        assert!(
            std::fs::read_to_string(dir.join("settings-continued.ini"))
                .unwrap()
                .contains("2x")
        );
        req("DELETE\tПроверка").unwrap();
        assert!(profile.exists());
        for n in [1, 2, 3, 0, 1] {
            desktop.change_mode(n).unwrap();
            assert_eq!(desktop.display(), n);
        }
    }
}
