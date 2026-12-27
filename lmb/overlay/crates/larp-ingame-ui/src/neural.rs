use super::*;
use crate::{telemetry::NrActivity as N,truth::Feature};

pub(super) fn activity(v:&View)->N{
    // A real frame wins over any edit saved for the next run. Pipeline truth
    // explains a launch-time block when the launcher forced the runtime off.
    if v.nr_activity!=N::Off{return v.nr_activity}
    if !v.settings.is_on(SettingId::DlssNr){return N::Off}
    let status=v.truth.status(Feature::Dlss5Nr);
    if let Status::Blocked{..}=status {
        let why=status.reason();
        if why.contains("model")||why.contains("bin/dlssnr"){N::Missing}
        else if why.contains("RTX"){N::Unsupported}
        else if why.contains("upscal"){N::NeedsDlss}
        else{N::Unavailable}
    }else{N::Off}
}
pub(super) fn label(now:N)->&'static str{
    match now {
        N::Off=>lang("Выкл.","Off"),
        N::Missing=>lang("Нет модели","Missing model"),
        N::NeedsDlss=>lang("Включи DLSS","Enable DLSS"),
        N::Waiting=>lang("Ожидание кадра","Waiting for frame"),
        N::Active=>lang("Активно","Active"),
        N::ActiveFp8=>lang("Активно · FP8","Active · FP8"),
        N::ActiveFp16=>lang("Активно · FP16","Active · FP16"),
        N::Driver=>lang("Обнови драйвер","Update driver"),
        N::Unsupported=>lang("Нужна GeForce RTX","Requires GeForce RTX"),
        N::Unavailable=>lang("Недоступно","Unavailable"),
        N::Failed=>lang("Ошибка NGX","NGX error")
    }
}
pub(super) fn help(v:&View)->&'static str{
    let now=activity(v);
    if v.pending.contains(SettingId::DlssNr)&&!v.settings.is_on(SettingId::DlssNr){
        return lang("Выключение сохранено. До перезапуска игры действует текущий режим.",
            "Turning off is saved. The current mode remains in use until restart.");
    }
    match now{
        N::Active|N::ActiveFp8|N::ActiveFp16=>lang("Нейрорендеринг обрабатывает кадры. Изменения вступят в силу после перезапуска игры.","Neural rendering is processing frames. Changes take effect after a restart."),
        N::Missing=>lang("Нет подходящей модели. Проверь nvngx_dlssnr.dll в bin/dlssnr/fp8 или bin/dlssnr/fp16 и перезапусти игру.","Check nvngx_dlssnr.dll in bin/dlssnr/fp8 or bin/dlssnr/fp16. Restart the game after installing the correct model."),
        N::NeedsDlss=>lang("Выбери масштабирование DLSS или DLSS с реконструкцией лучей. Проверь состояние после перезапуска.","Select DLSS or DLSS with Ray Reconstruction. Check the status again after restart."),
        N::Waiting=>lang("Нейрорендеринг запрошен. Ожидается подтверждение обработки кадра от NVIDIA NGX.","Neural rendering requested. Waiting for NVIDIA NGX to process a frame."),
        N::Driver=>lang("NVIDIA NGX требует более новый драйвер. После обновления перезапусти игру.","NVIDIA NGX requires a newer driver. Restart the game after updating it."),
        N::Unsupported=>lang("Для нейрорендеринга нужна совместимая GeForce RTX.","Neural rendering requires a compatible GeForce RTX."),
        N::Failed|N::Unavailable=>lang("Не удалось запустить нейрорендеринг. Подробности в журнале LMB. Проверь модель и драйвер.","Neural rendering is unavailable. Check the model, driver and LMB log."),
        N::Off if v.settings.is_on(SettingId::DlssNr)=>lang("Запрошено включение. Перезапусти игру, чтобы применить настройку. Если статус не изменится, проверь журнал LMB.","Enable requested. Restart the game to apply. If the status does not change, check the LMB log."),
        N::Off=>lang("Включи нейрорендеринг и перезапусти игру. Требуется масштабирование DLSS.","Enable neural rendering and restart the game. DLSS upscaling is required.")
    }
}
pub(super) fn status(p:&mut Painter,v:&View,right_x:f32,cy:f32)->f32{
    let now=activity(v);let name=label(now);
    let z=12.;
    let width=p.measure(name,ty(z,true),false);
    right(p,right_x,cy+4.,name,z,if now.processing(){OR}else{DIM});
    width+14.
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn nr_switch_only_once_in_expected_page_and_search(){
   let rows=Rows::vp(2,false);
   assert_eq!(rows.as_slice()[5],SettingId::DlssNr);
   for j in 0..9{assert_eq!(Rows::vp(j,true).as_slice().iter().filter(|&&id|id==SettingId::DlssNr).count(),usize::from(j==2));}
   for q in ["dlss 5","dlss5","DLSS_NR","длсс","нейрорендеринг","neural rendering"]{
     assert!(Rows::search(q,false).as_slice().contains(&SettingId::DlssNr),"{q}");
   }
 }
 #[test]fn nr_active_needs_driver_evidence(){
    let mut v=crate::shell::OverlayShell::new(Settings::defaults(),crate::showcase::display_4k(),0.).view();
    v.settings.set(SettingId::DlssNr,1);
    assert!(!activity(&v).processing());
    for state in [N::Waiting,N::Missing,N::Unavailable,N::Unsupported,N::NeedsDlss,N::Driver,N::Failed]{
      v.nr_activity=state;assert!(!activity(&v).processing());
    }
    for state in [N::ActiveFp8,N::ActiveFp16,N::Active]{
      v.nr_activity=state;v.settings.set(SettingId::DlssNr,0);
      assert_eq!(activity(&v),state);
    }
 }
}
