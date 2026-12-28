#[path="../../../../../ui_icons.rs"] mod icons;
use icons::{draw as icon,Icon};
use super::amber::*;
use larp_settings_core::profiles as vp;
fn vp_label(p:&mut Painter,t:&str,x:f32,y:f32,z:f32,c:Rgba,b:bool){p.text(t,x,y,TypeToken{size:z,line:z*1.35,semibold:b},c,false);}
impl AppState {
 fn vp_header(&mut self,p:&mut Painter,x:f32,y:f32){
    let extra=self.extra_width;
    let bx=|x1,y1,w,h|Rect::new(x+x1,y+y1,w,h);
    p.rect(bx(0.,0.,1280.+extra,78.),BASE,0.);p.rect(bx(0.,78.,248.,722.),BASE,0.);
    p.rect(bx(0.,77.,1280.+extra,1.),LINE,0.);p.rect(bx(247.,78.,1.,722.),LINE,0.);
    let pill=bx(24.,23.,62.,32.);
    p.border(pill,CYAN,2.,16.,None);
    p.text_center("LMB",pill.x+31.,y+45.,ty(18.),CYAN);
    vp_label(p,"Launcher",x+96.,y+46.,20.,WHITE,true);
    let name=vp::current(&self.settings).to_owned();
    let title=if name.is_empty(){loc("Мои пресеты","My presets")}else{&name};
    let field=bx(248.,18.,256.,40.);
    let bar=bx(792.+extra,18.,216.,40.);
    let news=bx(1024.+extra,20.,128.,36.);
    let lang=bx(1168.+extra,18.,80.,40.);
    for r in [field,bar,lang] {
       p.rect(r,WHITE.with_alpha(2),8.);
       p.border(r,LINE,1.,8.,None);
    }
    let title=fit(p,title,177.,14.);
    icon(p,Icon::Layers,field.x+15.,field.y+12.,16.,CYAN);
    vp_label(p,&title,field.x+42.,field.y+25.,14.,WHITE,true);
    icon(p,Icon::Down,field.right()-30.,field.y+12.,16.,WHITE);
    p.hit(PROFILES,Part::Button,field);self.mark(p,PROFILES,field);
    if self.page==Page::Controls{self.button(p,30010,bx(526.,18.,250.,40.),loc("Назначения клавиш","Key bindings"),false);}
    p.rect(news,if self.highlighted(WHATS_NEW){LINE}else{PANEL},8.);
    p.border(news,LINE,1.,8.,None);
    super::release_history::clock(p,news.x+12.,news.y+10.,16.);
    vp_label(p,loc("Что нового","What’s new"),news.x+37.,news.y+23.,14.,WHITE,true);
    p.hit(WHATS_NEW,Part::Button,news);
    icon(p,Icon::Search,bar.x+14.,bar.y+12.,16.,SUB);
    let active=self.page.list()&&(self.search_focused||!self.settings_search.is_empty());
    let query=if active{
        let text=format!("{}{}",self.settings_search,if self.search_focused{"|"}else{""});
        fit(p,&text,126.,14.)
    }else{loc("Поиск","Search").into()};
    vp_label(p,&query,bar.x+42.,bar.y+25.,14.,if active{WHITE}else{SUB},false);
    p.hit(FIND,Part::Button,bar);
    if active{
        let target=Rect::new(bar.x,bar.y,bar.w-40.,bar.h);
        p.hit(SETTINGS_SEARCH,Part::Value,target);
        if self.search_focused{p.border(bar,CYAN,1.,8.,None);}
        if !self.settings_search.is_empty(){
            let clear=Rect::new(bar.right()-40.,bar.y,40.,40.);
            p.text_center("×",clear.x+20.,bar.y+26.,ty(18.),WHITE);
            p.hit(SETTINGS_SEARCH_CLEAR,Part::Button,clear);
        }
    }else{
        let key=Rect::new(bar.right()-62.,bar.y+8.,48.,24.);
        p.rect(key,PANEL,4.);p.border(key,LINE,1.,4.,None);
        p.text_center("Ctrl+F",key.x+24.,key.y+16.,ty(11.),WHITE);
        self.mark(p,FIND,bar);
    }
    for (j,id,label) in [(0,LANG_RU,"RU"),(1,LANG_EN,"EN")] {
        let r=Rect::new(lang.x+40.*j as f32,lang.y,40.,40.);
        let active=(j==0)==(larp_ui::i18n::language()=="ru");
        if active||self.highlighted(id){p.rect(r.inset(3.,6.),if active{CYAN}else{LINE},6.);}
        p.text_center(label,r.x+20.,r.y+24.,ty(12.),if active{DARK}else{SUB});
        p.hit(id,Part::Button,r);
    }
    for (j,(&title,rect)) in TABS.iter().zip(tab_rects(p,x,y)).enumerate(){
      let title=if j==9{super::appearance::title()}else{title};
      let id=NAV+j as u32;let selected=self.page.tab()==Some(j);
      if selected||self.highlighted(id){p.rect(rect,if selected{Rgba::hex(0x342418)}else{PANEL},10.);}
      let color=if selected{CYAN}else{WHITE};
      let c=if selected{CYAN}else{SUB};
      let glyph=[Icon::Home,Icon::Layers,Icon::Monitor,Icon::Gamepad,Icon::Sliders,Icon::Flask,Icon::Play,Icon::Grid,Icon::Tools,Icon::Palette][j];
      icon(p,glyph,rect.x+17.,rect.y+14.,17.,c);
      vp_label(p,title,rect.x+50.,rect.y+29.,16.,color,selected);
      p.hit(id,Part::Button,rect);
    }
    for dy in [382.,616.]{p.rect(bx(24.,dy,200.,1.),LINE,0.);}
    for (glyph,dy) in [(Icon::Gpu,634.),(Icon::Cpu,661.),(Icon::Ram,688.)]{
        icon(p,glyph,x+24.,y+dy,15.,if dy==634.{CYAN}else{SUB});
    }
    let gpu=self.hw.gpu.as_deref().unwrap_or("GPU").trim_start_matches("NVIDIA ");
    let gpu=fit(p,gpu,176.,14.);
    vp_label(p,&gpu,x+49.,y+646.,14.,WHITE,true);
    let cpu=fit(p,vp::cpu_title(),176.,14.);
    vp_label(p,&cpu,x+49.,y+673.,14.,SUB,false);
    vp_label(p,&format!("VRAM {:.0} {}    |    {} {:.0} {}",self.hw.dedicated_mib.unwrap_or_default()as f64/1024.,loc("ГБ","GB"),loc("ОЗУ","RAM"),self.hw.ram_mib as f64/1024.,loc("ГБ","GB")),x+49.,y+700.,13.,SUB,true);
    vp_label(p,concat!("LMB   ",env!("CARGO_PKG_VERSION")),x+24.,y+767.,13.,SUB,true);
 }
 fn vp_home(&mut self,p:&mut Painter,x:f32,y:f32){
    let extra=self.extra_width;
    let bx=|x1,y1,w,h|Rect::new(x+x1,y+y1,w,h);
    vp_label(p,"Home",x+280.,y+125.,26.,WHITE,true);
    self.button(p,GAME,bx(1012.+extra,91.,236.,44.),if self.game.is_some(){"Change game"}else{"Choose game"},false);
    vp_label(p,"Larp More Better",x+310.,y+220.,42.,WHITE,true);
    let get=|s:&str,k:&str|self.settings.get(s,k).and_then(|v|v.scalar_text()).unwrap_or_default();
    let size=get("display","resolution");let up=get("graphics","upscaler");let fg=get("graphics","fg_multiplier");
    let display=if size.is_empty()||size=="match_monitor"{self.hw.resolution.clone().unwrap_or_else(||loc("Как у монитора","Display").into())}else{size};
    let text=format!("{}   ·   {}   ·   {} {}",display,if up.is_empty(){"AUTO".to_owned()}else{up.to_uppercase()},loc("Генерация","Frame gen"),if fg.is_empty(){tr("Off")}else{tr(&fg)});
    vp_label(p,&text,x+310.,y+258.,15.,WHITE,false);
    self.button(p,PLAY,bx(310.,291.,165.,52.),"PLAY",false);
    self.button(p,NAV+1,bx(488.,291.,218.,52.),loc("Настройки графики","Graphics settings"),false);
    vp_label(p,"Quality preset",x+280.,y+444.,20.,WHITE,true);
    self.button(p,PROFILES,bx(1058.+extra,414.,190.,39.),loc("Мои пресеты","My presets"),false);
    self.cards(p,x+280.,y+466.,968.+extra,self.writable());
    vp_label(p,"System health",x+280.,y+618.,20.,WHITE,true);
    let issues=self.health.as_ref().map(|r|r.checks.iter().filter(|c|matches!(c.severity,HealthSeverity::Critical|HealthSeverity::Warning)).count());
    let info=match issues{Some(0)=>tr("All good").to_owned(),Some(n)=>format!("{}  {n}",loc("Проблем","Issues")),None=>tr("Checking your PC…").to_owned()};
    self.button(p,VIEW_STATUS,bx(1028.+extra,587.,220.,43.),&info,false);
    let samples=[
     (loc("Драйвер GPU","GPU driver"),self.hw.driver_version.clone().unwrap_or_else(||"—".into())),
     (loc("Видеопамять","Video memory"),format!("{:.1} {}",self.hw.dedicated_mib.unwrap_or(0)as f32/1024.,loc("ГБ","GB"))),
     (loc("Оперативная память","RAM"),format!("{:.0} {}",self.hw.ram_mib as f32/1024.,loc("ГБ","GB"))),
     (loc("Частота экрана","Refresh rate"),self.hw.refresh.map(|n|format!("{} {}",n,loc("Гц","Hz"))).unwrap_or_else(||"—".into()))];
    boxy(p,bx(280.,640.,968.+extra,76.),PANEL);
    for(j,(title,value))in samples.iter().enumerate(){let xx=x+300.+j as f32*(237.+extra/4.);vp_label(p,title,xx,y+668.,15.,WHITE,true);vp_label(p,value,xx,y+697.,15.,SUB,false)}
    let mut actions = Vec::new();
    if !self.installed { actions.push((STEAM,"Add to Steam".to_owned())); }
    if self.cfg.achievements.enabled { actions.push((HOME_ACHIEVEMENTS_PILL,"Achievements".to_owned())); }
    if self.native_backend.is_some() { actions.push((OPEN_NATIVE_SETUP,"Native Setup".to_owned())); }
    if let Some(clean) = self.cleanup.label(true) { actions.push((CLEAN,clean)); }
    let mods = if self.cfg.mods.clean_launch {
        loc("Включить моды","Enable mods")
    } else if self.mod_inv.mods_active(false) {
        loc("Отключить моды","Disable mods")
    } else { "Mods" };
    actions.push((HOME_MODS_PILL,mods.to_owned()));
    let width=(980.+extra)/actions.len() as f32 - 12.;
    for (i,(id,name)) in actions.into_iter().enumerate(){
        let r=bx(280.+(width+12.)*i as f32,725.,width,52.);
        if id==HOME_ACHIEVEMENTS_PILL && width>=244. {
            self.paint_home_trophy_pill(p,r);
        } else if id==CLEAN {
            self.confirmable(p,id,r,&name,false);
        } else {
            self.button(p,id,r,&name,id==HOME_MODS_PILL && self.cfg.mods.clean_launch);
        }
    }
    if self.native_install() && !self.native_setup.ready_to_play {
        let state = &self.native_setup;
        let progress = if state.scanning {state.current_item.clone()} else {state.texture_progress_text()};
        let text = fit(p,&format!("{} · {}",progress,state.free_space_text()),880.+extra,font::CAPTION);
        label(p,&text,x+310.,y+380.,font::CAPTION,AMBER);
    }
    self.paint_home_banners(p,x+extra-8.,y+72.);
 }
 fn vp_modal(&mut self,p:&mut Painter,x:f32,y:f32){
    if !self.vp.open&&!self.vp.health&&!self.vp.keys{return}
    let center=x+self.extra_width/2.;
    let screen=Rect::new(0.,0.,1280.+self.extra_width,800.+2.*y);p.rect(screen,Rgba::hex(0x000000).with_alpha(163),0.);p.hit(CLOSE,Part::Button,screen);
    if self.vp.keys{
       let r=Rect::new(center+45.,y+40.,1190.,720.);boxy(p,r,PANEL);
       vp_label(p,loc("Клавиатура и мышь","Keyboard & mouse"),r.x+24.,r.y+40.,21.,WHITE,true);
       vp_label(p,loc("Выбери действие и нажми клавишу. Delete снимает назначение. Esc закрывает окно.","Select an action and press a key. Delete clears, Esc closes."),r.x+325.,r.y+40.,14.,SUB,false);
       let values=vp::key_list(&self.settings);
       for(j,(_,ru,en))in vp::KEYS.iter().enumerate(){
          let xx=r.x+22.+(j/20)as f32*578.;let yy=r.y+59.+(j%20)as f32*30.;
          let rect=Rect::new(xx,yy,566.,29.);let id=30300+j as u32;
          let selecting=self.vp.capture==Some(j);
          if selecting||self.highlighted(id){p.rect(rect,Rgba::hex(0x3e2918),7.)}
          vp_label(p,loc(ru,en),xx+10.,yy+20.,15.,WHITE,false);
          p.text_right(if selecting{"…"}else{&values[j]},xx+548.,yy+20.,ty(14.),CYAN,false);
          p.hit(id,Part::Button,rect)
       }
       self.button(p,CLOSE,Rect::new(r.right()-177.,r.bottom()-52.,155.,38.),"Close",false);
       vp_label(p,loc("Радио в машине    Q / E — станции    ·    Колёсико — разделы","Car radio    Q / E stations    ·    Mouse wheel categories"),r.x+28.,r.bottom()-25.,14.,SUB,false);
       return
    }
    if self.vp.health{
       let r=Rect::new(center+344.,y+200.,592.,290.);
       if let Some((top,c))=self.health_panel(p,r){health_detail(p,r,top,&c)}
       self.button(p,CLOSE,Rect::new(center+550.,y+510.,180.,45.),"Close",false);return
    }
    let names=self.vp.names.clone();let editing=self.vp.new.is_some()||self.vp.remove.is_some();
    let h=if editing{196.}else{183.+names.len().min(12)as f32*42.};
    let xx=x+248.;let yy=y+70.;let r=Rect::new(xx,yy,400.,h);
    boxy(p,r,PANEL);p.hit(CLOSE,Part::Button,r);
    vp_label(p,loc("Мои пресеты","My presets"),xx+18.,yy+34.,18.,WHITE,true);
    if editing{
      let s=if let Some(n)=&self.vp.remove{format!("{} «{}»?",loc("Удалить","Delete"),n)}else{format!("{}    {}│",loc("Название","Name"),self.vp.new.as_deref().unwrap_or(""))};
      let t=fit(p,&s,360.,16.);label(p,&t,xx+18.,yy+91.,16.,WHITE);
      self.button(p,CANCEL_VP,Rect::new(xx+18.,yy+132.,172.,44.),"Cancel",false);
      self.button(p,CONFIRM,Rect::new(xx+204.,yy+132.,178.,44.),if self.vp.remove.is_some(){"Delete"}else{"Save"},true);
    }else{
      for (j,n)in names.iter().take(12).enumerate(){
        let top=yy+49.+42.*j as f32;let active=vp::current(&self.settings)==n;
        let r=Rect::new(xx+12.,top,376.,40.);
        if active||self.highlighted(SELECT+j as u32){p.rect(r,Rgba::hex(0x39271a),9.);}
        let t=fit(p,n,287.,16.);label(p,&t,xx+24.,top+26.,16.,if active{CYAN}else{WHITE});
        p.hit(SELECT+j as u32,Part::Button,Rect::new(r.x,top,330.,40.));
        if active{vp_label(p,"✓",xx+312.,top+25.,15.,CYAN,true);}
        let left=xx+352.;let ink=if self.highlighted(DELETE+j as u32){PINK}else{SUB};
        p.border(Rect::new(left,top+15.,12.,13.),ink,1.5,2.,None);p.rect(Rect::new(left-2.,top+12.,16.,1.6),ink,0.);p.rect(Rect::new(left+3.,top+9.,6.,2.),ink,0.);
        p.hit(DELETE+j as u32,Part::Button,Rect::new(left-12.,top,40.,40.));
      }
      vp_label(p,loc("Изменения в лаунчере и F10 сохраняются","Changes in the launcher and F10 are saved"),xx+18.,yy+h-102.,14.,SUB,false);
      vp_label(p,loc("в выбранном пресете. Оформление общее.","to this preset. Appearance is shared."),xx+18.,yy+h-81.,14.,SUB,false);
      self.button(p,CREATE,Rect::new(xx+18.,yy+h-62.,364.,44.),loc("+  Сохранить как…","+  Save as…"),true)
    }
 }
}
