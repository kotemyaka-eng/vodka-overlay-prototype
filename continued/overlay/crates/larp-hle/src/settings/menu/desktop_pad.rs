//! Bridge for 0.9.2 controller options. The native layout owns every swap.
use super::{catalog, change, modern::clean, State};
use crate::modules::gameinput::remap::{self, Set};
use std::fmt::Write as _;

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
const RU: &[&str] = &["A / Крест","B / Круг","X / Квадрат","Y / Треугольник","LB / L1","RB / R1","LT / L2","RT / R2","LS / L3","RS / R3","Крестовина ↑","Крестовина ↓","Крестовина ←","Крестовина →","Menu / Options","View / Тачпад"];
const EN: &[&str] = &["A / Cross","B / Circle","X / Square","Y / Triangle","LB / L1","RB / R1","LT / L2","RT / R2","LS / L3","RS / R3","D-pad Up","D-pad Down","D-pad Left","D-pad Right","Menu / Options","View / Touchpad"];
const _: () = assert!(ACTIONS.len()==catalog::PAD_ACTIONS.len() && RU.len()==remap::OPTIONS.len() && EN.len()==RU.len());

pub(super) fn choices(s:&State, out:&mut String) {
    let layout=change::Layout::read(s);
    let list=|text:&[&str]| text.iter().enumerate().map(|(i,b)|format!("{i}={b}")).collect::<Vec<_>>().join("|");
    let ru=list(RU);
    let en=list(EN);
    for (i,title) in ACTIONS.iter().enumerate() {
        let Some(a)=change::pad_action(i as u8) else { continue };
        let group=match a.set {
            Some(Set::Foot)=>"foot",Some(Set::Drive)=>"drive",Some(Set::Boat)=>"boat",
            Some(Set::Fly)=>"fly",Some(Set::Drone)=>"drone",None=>"shared"
        };
        let pressed=layout.pressing(&a);
        let selected=pressed.first().copied().unwrap_or(255);
        let (ru_note,en_note)=if a.set.is_none() {
            ("Действует во всех группах. Занятые кнопки меняются местами.","Applies across all groups. Assigned buttons swap places.")
        } else {
            ("Выбери кнопку Xbox или PlayStation. Если она занята, действия поменяются местами.","Choose the Xbox or PlayStation button. Assigned buttons swap places.")
        };
        let (prefix_ru,prefix_en)=if pressed.len()!=1 {
            let names=|buttons:&[&str]| pressed.iter().map(|&i|buttons[i as usize]).collect::<Vec<_>>().join(", ");
            if pressed.is_empty() {("255=Нет кнопки|".into(),"255=Unassigned|".into())}
            else {(format!("255={}|",names(RU)),format!("255={}|",names(EN)))}
        }else{(String::new(),String::new())};
        let index=if pressed.len()!=1{255}else{selected};
        let _=writeln!(out,"ROW\t5\tp{i}\tpad_{group}_{i}\tchoice\t{title}\t{index}\t{prefix_ru}{ru}\t{ru_note}\t{}\t{prefix_en}{en}\t{en_note}",clean(a.words.label));
    }
}

pub(super) fn words(key:&str)->Option<(&'static str,&'static str)> {
    Some(match key {
        "controller_light_bar" => ("Эффект подсветки", "Во время погони подсветка повторяет полицейские огни. Выключи эффект, чтобы сохранить выбранный цвет."),
        "controller_light_bar_color" => ("Цвет подсветки", "Основной цвет подсветки вне погони."),
        "controller_light_bar_jason" => ("Цвет для Джейсона", "Заменяет основной цвет при игре за Джейсона."),
        "controller_light_bar_lucia" => ("Цвет для Люсии", "Заменяет основной цвет при игре за Люсию."),
        "controller_wanted_stars" => ("Звёзды розыска", "Светодиоды DualSense показывают уровень розыска."),
        "controller_speaker" => ("Вывод звука", "Звонки, GPS и полицейская рация в динамике DualSense. При подключении наушников динамик отключается."),
        "controller_speaker_volume" => ("Громкость динамика", "Громкость динамика DualSense от 1 до 10."),
        "controller_mute_button" => ("Кнопка отключения звука", "Кнопка отключения звука переключает динамик и основной выход."),
        "controller_speaker_phone" => ("Телефон и GPS", "Телефон и голосовая навигация через динамик DualSense."),
        "controller_cop_scanner" => ("Полицейская рация", "Полицейская рация через динамик DualSense."),
        "controller_connection" => ("Подключение", "В режиме «Авто» используется кабель при наличии, иначе Bluetooth."),
        "controller_vibration_strength" => ("Сила вибрации", "Сила вибрации DualSense. Убедись, что вибрация включена в самой игре."),
        "controller_haptics_boost" => ("Усиление отдачи", "Усиление тактильной отдачи DualSense по USB и Bluetooth."),
        "controller_trigger_strength" => ("Усилие курков", "Общая сила сопротивления курков DualSense. Стандартное значение — 10."),
        "controller_trigger_aim" => ("Прицеливание", "Сопротивление L2 во время прицеливания."),
        "controller_trigger_shoot" => ("Стрельба", "Сопротивление R2 при стрельбе."),
        "controller_trigger_brake" => ("Торможение", "Сопротивление L2 при торможении."),
        "controller_trigger_gas" => ("Газ", "Сопротивление R2 при разгоне."),
        "controller_trigger_stiffness" => ("Постоянное сопротивление", "Постоянное сопротивление курков на DualSense."),
        "controller_touchpad" => ("Сенсорная панель", "Сенсорная панель для карты и жестов вне карты."),
        "controller_touchpad_sensitivity" => ("Чувствительность", "Скорость перемещения и масштаба карты, чувствительность к жестам."),
        "controller_touchpad_invert" => ("Инверсия карты", "Изменяет направление перемещения карты вслед за пальцем."),
        "controller_swipe_up" => ("Свайп вверх", "Назначение жеста на сенсорной панели вне карты."),
        "controller_swipe_down" => ("Свайп вниз", "Назначение жеста на сенсорной панели вне карты."),
        "controller_swipe_left" => ("Свайп влево", "Назначение жеста на сенсорной панели вне карты."),
        "controller_swipe_right" => ("Свайп вправо", "Назначение жеста на сенсорной панели вне карты."),
        "controller_swipe_up_hold" => ("Свайп вверх с удержанием", "Кнопка удерживается, пока палец остаётся на панели после жеста."),
        "controller_swipe_down_hold" => ("Свайп вниз с удержанием", "Кнопка удерживается, пока палец остаётся на панели после жеста."),
        "controller_swipe_left_hold" => ("Свайп влево с удержанием", "Кнопка удерживается, пока палец остаётся на панели после жеста."),
        "controller_swipe_right_hold" => ("Свайп вправо с удержанием", "Кнопка удерживается, пока палец остаётся на панели после жеста."),
        "controller_edge_left_paddle" => ("Левый лепесток", "Дополнительная кнопка DualSense Edge. Работа на устройстве требует проверки."),
        "controller_edge_right_paddle" => ("Правый лепесток", "Дополнительная кнопка DualSense Edge. Работа на устройстве требует проверки."),
        "controller_edge_left_fn" => ("Левая Fn", "Дополнительная кнопка DualSense Edge. Работа на устройстве требует проверки."),
        "controller_edge_right_fn" => ("Правая Fn", "Дополнительная кнопка DualSense Edge. Работа на устройстве требует проверки."),
        _=>return None,
    })
}

pub(super) fn value(raw:&str,en:bool)->String {
    if let Some(inner)=raw.strip_prefix("default (").and_then(|v|v.strip_suffix(')')){
        if inner=="auto" {return if en{"Default".into()}else{"По умолчанию".into()}}
        return format!("{} ({})",if en{"Auto"}else{"Авто"},value(inner,en));
    }
    if en { return match raw {"usb"=>"USB","bluetooth"=>"Bluetooth","off"=>"Off","on"=>"On","auto"=>"Auto","both"=>"Both",other=>other}.to_owned(); }
    match raw {
        "blue"=>"Синий","red"=>"Красный","amber"=>"Янтарный","magenta"=>"Пурпурный","green"=>"Зелёный","purple"=>"Фиолетовый","white"=>"Белый",
        "on"=>"Вкл.","off"=>"Выкл.","auto"=>"Авто","both"=>"Оба","map"=>"Карта","swipes"=>"Жесты","map and swipes"=>"Карта и жесты",
        "low"=>"Низкое","medium"=>"Среднее","high"=>"Высокое","max"=>"Макс.","controller speaker"=>"Динамик",
        "controller's own"=>"Цвет геймпада","light bar color"=>"Основной цвет","Match trigger strength"=>"Общее усилие",
        "bluetooth"=>"Bluetooth","usb"=>"USB","cross"=>"Крест","circle"=>"Круг","square"=>"Квадрат","triangle"=>"Треугольник",
        "options"=>"Options","touchpad click"=>"Клик по панели","d-pad up"=>"Крестовина ↑","d-pad down"=>"Крестовина ↓",
        "d-pad left"=>"Крестовина ←","d-pad right"=>"Крестовина →",other=>other
    }.to_owned()
}
