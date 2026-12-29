// VODKA Continued, 2026-12-28. Share skuzadev's frame generation reports (06767b18, e64bf0c1).
// SPDX-License-Identifier: GPL-3.0-or-later
//! What F10 says about frame generation: whether the saved choice can run in
//! this session, the rate it is held to, and what the player can do instead.

use super::*;
use larp_overlay::generation::{self, Backend, Blocked, Choice, DlssStack, MULTIPLIER, Report};
pub(super) use larp_overlay::generation::{GENERATOR, auto_label};

pub(super) fn report(s: &State, key: &str) -> Report {
    choice(s).map(|choice| generation::report(&s.menu.frame_gen, choice, key)).unwrap_or_default()
}

pub(super) fn facts(s: &State, key: &str) -> Vec<(String, String)> {
    generation::facts(&s.menu.frame_gen, key)
}

/// The generator's row stands on Auto.
pub(super) fn is_auto(s: &State, opt: &Opt) -> bool {
    opt.def.key == GENERATOR && saved(s, opt).is_none()
}

fn saved(s: &State, opt: &Opt) -> Option<f64> {
    let pick = s.menu.shown_index(Item::Option(opt.def.key)).or(opt.wanted);
    opt.env.as_ref().map(|e| e.1).or_else(|| pick.map(|i| opt.def.choices[i].value))
}

fn choice(s: &State) -> Option<Choice> {
    let generator = option(s, GENERATOR)?;
    let generated = saved(s, option(s, MULTIPLIER)?).unwrap_or(0.0);
    Some(Choice {
        rate: generated as u32 + 1,
        saved: saved(s, generator).and_then(Backend::from_setting),
        run: generator.written().and_then(Backend::from_setting),
    })
}

/// Live values for the desktop panel. Never infer the running rate from a saved request.
pub(super) fn desktop_packet(s: &State) -> String {
    use std::fmt::Write as _;
    let live=&s.menu.frame_gen;
    let running=live.running.map_or_else(String::new,|(b,n)|format!("{} {n}×", b.name()));
    let auto=live.auto.map_or("",Backend::name);
    let list=live.ready().map(Backend::name).collect::<Vec<_>>().join(", ");
    let mut out=format!("FG\t{running}\t{list}\t{auto}");
    for key in [MULTIPLIER,GENERATOR] {
        let report=report(s,key);
        let en=report.notice.as_deref().unwrap_or("");
        let ru=desktop_hint(s,&report);
        let _=write!(out,"\t{}\t{}",modern::clean(&ru),modern::clean(en));
    }
    out
}

fn desktop_hint(s:&State,report:&Report)->String{
    let live=&s.menu.frame_gen;
    let Some(c)=choice(s) else{return String::new()};
    if report.notice.is_none(){return String::new()}
    let wanted=c.saved.or(live.auto).unwrap_or_else(||{
        if matches!(live.of(Backend::Dlss),Err(Blocked::RequiresNvidia)){Backend::Fsr}else{Backend::Dlss}
    });
    let name=wanted.name();
    if let Some(max)=report.tag.as_deref().and_then(|t|t.strip_suffix("x maximum")){
        let mut tip=format!("Максимум {max}× для {name}.");
        if let Some(alt)=live.ready().find(|&b| b!=wanted && live.of(b).is_ok_and(|cap|cap.known && cap.most>=c.rate)){
            tip.push_str(&format!(" Для {}× выбери {}.",c.rate,alt.name()));
        }else if wanted==Backend::Dlss && live.dlss_stack==DlssStack::Native && max=="2"{
            tip.push_str(" На RTX 40 для 3× и 4× включи разблокировку генерации в лаунчере и перезапусти игру.");
        }
        return tip;
    }
    if report.tag.as_deref()==Some("Not running"){
        return "Включи масштабирование DLSS, FSR или XeSS.".into()
    }
    let mut text=match live.of(wanted){
        Err(Blocked::Startup|Blocked::XessChosen) => format!("Для перехода на {name} перезапусти игру."),
        Err(Blocked::NeedsUnlock) => "Для RTX 20 и 30 включи разблокировку генерации или DLSS INT8 в лаунчере и перезапусти игру.".into(),
        Err(Blocked::NotInstalled) => format!("Генератор {name} не установлен. Установи компонент в лаунчере и перезапусти игру."),
        Err(Blocked::RequiresNvidia) => format!("{name} требует видеокарту NVIDIA RTX."),
        Err(Blocked::Stopped) => format!("{name} остановлен после ошибок. Перезапусти игру."),
        Err(Blocked::NoUpscaler) => "Включи масштабирование DLSS, FSR или XeSS и перезапусти игру.".into(),
        Err(Blocked::GameBuild) => "Эта сборка игры не поддерживает генерацию кадров.".into(),
        Err(Blocked::Unsupported(_)) => format!("{name} недоступен в текущей конфигурации."),
        Ok(_) => "Смена генератора завершится после перезапуска игры.".into(),
    };
    if let Some(alt)=live.ready().find(|&b|b!=wanted){
        text.push_str(&format!(" Сейчас доступен {}.",alt.name()));
    }
    text
}
