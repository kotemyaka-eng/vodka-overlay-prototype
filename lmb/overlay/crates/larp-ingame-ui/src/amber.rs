// Graphite panels for LMB. Uses the stock hit map, setting metadata and frame timings.
use super::*;
use larp_ui::i18n::{language,tr};
const OR:Rgba=Rgba::hex(0xff922f);
const FG:Rgba=Rgba::hex(0xfaf9f7);
const DIM:Rgba=Rgba::hex(0xb9b8b8);
const LINE:Rgba=Rgba::hex(0xffffff).with_alpha(5);
fn lang(ru:&'static str,en:&'static str)->&'static str{if language()=="ru"{ru}else{en}}
fn ty(z:f32,b:bool)->TypeToken{TypeToken{size:z,line:z*1.35,semibold:b}}
fn txt(p:&mut Painter,x:f32,y:f32,s:&str,z:f32,c:Rgba,b:bool){p.text(s,x,y,ty(z,b),c,false);}
fn right(p:&mut Painter,x:f32,y:f32,s:&str,z:f32,c:Rgba){p.text_right(s,x,y,ty(z,true),c,false);}
fn short(p:&mut Painter,s:&str,w:f32,z:f32)->String{
 let mut t=tr(s).to_owned();if p.measure(&t,ty(z,true),false)>w{
 while !t.is_empty()&&p.measure(&t,ty(z,true),false)>w-16.{t.pop();} t.push('…');}t
}
fn hit(p:&mut Painter,n:u32,x:f32,y:f32,w:f32,h:f32){p.hit(n,Part::Button,Rect::new(x,y,w,h));}
fn brand(p:&mut Painter,x:f32,y:f32,z:f32){
 for k in 0..3{for j in 0..6{p.rect(Rect::new(x+(k*8+5-j)as f32*z,y+3.*j as f32*z,4.*z,3.8*z),OR.with_alpha(105+k as u8*75),0.);}}
}
fn scale(p:&Painter)->f32{(p.full_w()*p.s/860.).min(p.full_h()*p.s/690.).min(1.)}
pub(super) fn hud(p:&mut Painter,v:&View){
 let old=p.s;let fw=p.full_w()*old;let fh=p.full_h()*old;
 p.s=(fw/550.).min(fh/365.).min(1.);
 p.set_opacity(v.hud_vis);
 let st=&v.status;let f=&v.stats;
 let (base,out)=base_and_output_fps(f,st).unwrap_or((f.fps,f.fps));
 let (low,_)=base_and_output_low1_fps(f,st).unwrap_or((f.low1_fps,f.low1_fps));
 let full=v.hud_morph>0.5;
 let (w,h) = if full{(410.,322.)}else{(494.,27.)};
 let x=if full{fw/p.s-w-12.}else{(fw/p.s-w)*0.5};
 let y=if full{12.}else if v.bottom{fh/p.s-h-2.}else{2.};
 let rect=Rect::new(x,y,w,h);p.rect(rect,Rgba::hex(0x121316).with_alpha(if full{212}else{166}),8.);
 p.border(rect,WHITE.with_alpha(52),1.,8.,None);p.push_clip(rect);
 let unit=lang("мс","ms");let gb=lang("ГБ","GB");
 let fg=if out>base+0.5{format!("{out:.0}")}else{"—".to_owned()};
 if !full{
 brand(p,x+12.,y+8.,0.62);
 for (dx,s,c) in [(34.,format!("{base:.0} FPS"),FG),(106.,"MFG".into(),DIM),(143.,fg,OR),(186.,format!("{:.1} {unit}",f.frame_ms),FG),(262.,format!("1% low   {low:.0}"),FG),(358.,format!("{}×{}",v.display.width,v.display.height),FG)]{txt(p,x+dx,y+18.,&s,13.,c,true);}
 for dx in [95.,175.,251.,347.]{p.rect(Rect::new(x+dx,y+6.,1.,15.),WHITE.with_alpha(64),0.);}
 }else{
 let l=x+18.;let r=x+w-18.;
 txt(p,l,y+35.,lang("Игра","Game"),14.,FG,false);txt(p,l+49.,y+37.,&format!("{base:.0} FPS"),23.,FG,true);
 txt(p,l+202.,y+35.,"MFG",14.,FG,false);right(p,r,y+37.,&format!("{fg} FPS"),23.,OR);
 for (dy,k,s) in [(68.,lang("Генерация кадров","Frame generation"),if out>base+0.5{format!("{} {}×",st.fg_name,st.fg_factor)}else{tr("Off").into()}),(96.,lang("Масштабирование","Upscaling"),st.upscaler.into()),(128.,lang("Время кадра","Frame time"),format!("{:.1} {unit}",f.frame_ms))]{txt(p,l,y+dy,k,14.,FG,false);right(p,r,y+dy,&s,14.,FG);}
 sparkline(p,v,Rect::new(l,y+138.,w-36.,58.));
 let peak=v.spark.iter().take(v.spark_n).copied().fold(0.0f32,f32::max);
 txt(p,l,y+220.,&format!("1% low   {low:.0}"),13.,FG,true);
 let rare=v.low01/(if out>base+0.5{st.fg_factor.max(1)as f32}else{1.});
 txt(p,l+126.,y+220.,&format!("0,1% low   {rare:.0}"),13.,FG,true);
 txt(p,l+115.,y+128.,&format!("· {:.1} {}",v.span,lang("с","s")),12.,DIM,false);
 right(p,r,y+220.,&format!("{}    {peak:.1} {unit}",lang("Пик","Peak")),14.,FG);
 p.rect(Rect::new(l,y+234.,w-36.,1.),LINE,0.);
 for (dx,dy,k,s) in [(0.,263.,"GPU",f.gpu_ms.map_or("—".into(),|g|format!("{g:.1} {unit}"))),(202.,263.,"CPU",format!("{:.1} {unit}",f.cpu_ms)),(0.,294.,"VRAM",format!("{:.1} / {:.1} {gb}",st.vram_used_gb,st.vram_total_gb)),(202.,294.,lang("ОЗУ","RAM"),format!("{:.1} {gb}",st.ram_used_gb))]{
 txt(p,l+dx,y+dy,k,13.,DIM,true);right(p,l+dx+170.,y+dy,&s,14.,FG);}
 }
 p.pop_clip();p.set_opacity(1.);p.s=old;
}
pub(super) fn menu(p:&mut Painter,v:&View){
 let old=p.s;let fw=p.full_w()*old;let fh=p.full_h()*old; p.s=scale(p);
 let w=fw/p.s;let h=fh/p.s;
 let x=(v.origin[0]/p.s).clamp(12.,w-832.);let y=(v.origin[1]/p.s).clamp(12.,h-668.);
 let rr=x+794.;let left=x+236.;
 p.set_opacity(v.sheet);let card=Rect::new(x,y,820.,656.);
 hit(p,node::SCRIM,0.,0.,w,h);p.hit(node::SHEET,Part::Button,card);
 p.rect(card,Rgba::hex(0x101215).with_alpha(245),16.);
 p.border(card,WHITE.with_alpha(45),1.,16.,None);p.push_clip(card);
 p.rect(Rect::new(x,y,820.,64.),Rgba::hex(0x0c0e0f).with_alpha(230),0.);
 p.rect(Rect::new(x,y+64.,210.,548.),Rgba::hex(0x0c0e0f).with_alpha(206),0.);
 p.rect(Rect::new(x+209.,y+64.,1.,548.),LINE,0.);
 hit(p,6100,x,y,820.,64.);brand(p,x+18.,y+22.,1.);
 txt(p,x+58.,y+40.,lang("Настройки","Settings"),20.,FG,true);
 for (dx,w) in [(210.,227.),(449.,205.),(666.,80.)]{p.rect(Rect::new(x+dx,y+12.,w,40.),WHITE.with_alpha(3),8.);}
 let name=if v.profile.as_str().is_empty(){lang("Мои пресеты","My presets")}else{v.profile.as_str()};
 let name=short(p,name,177.,14.);txt(p,x+225.,y+37.,&name,14.,FG,true);
 p.segment([x+411.,y+30.],[x+416.,y+35.],1.6,OR);p.segment([x+416.,y+35.],[x+421.,y+30.],1.6,OR);
 hit(p,6101,x+210.,y+12.,227.,40.);
 let q=if v.query.as_str().is_empty(){if v.searching{"|"}else{lang("Поиск","Search")}}else{v.query.as_str()};
 let q=short(p,q,106.,14.);txt(p,x+462.,y+37.,&q,14.,if v.searching{OR}else{DIM},false);
 right(p,x+642.,y+36.,if v.query.as_str().is_empty(){"Ctrl+F"}else{"×"},15.,DIM);
 hit(p,6102,x+449.,y+12.,170.,40.);hit(p,6103,x+619.,y+12.,35.,40.);
 for (j,key) in ["RU","EN"].iter().enumerate(){let xx=x+670.+j as f32*36.;if (j==0)==(language()=="ru"){p.rect(Rect::new(xx,y+16.,36.,32.),WHITE.with_alpha(28),6.);}
 txt(p,xx+9.,y+36.,key,12.,FG,true);hit(p,6104+j as u32,xx,y+12.,36.,40.);}
 txt(p,x+782.,y+39.,"×",24.,FG,false);hit(p,node::SCRIM,x+760.,y+4.,60.,54.);
 let pages=if language()=="ru"{["Экран","Графика","DLSS и кадры","Свет и тени","Мир и транспорт","Управление","Эксперименты","Достижения","Интерфейс"]}else{["Display","Graphics","DLSS & frames","Light & shadows","World & traffic","Controls","Experimental","Achievements","Interface"]};
 for (j,s) in pages.iter().enumerate(){
 let yy=y+74.+48.*j as f32+if j>=5{14.}else{0.}+if j==8{94.}else{0.};
 let active=j==v.page;let c=if active{OR}else{FG};
 if active{p.rect(Rect::new(x+8.,yy,193.,44.),OR.with_alpha(10),10.);}
 let bx=x+21.;let by=yy+15.;
 p.border(Rect::new(bx,by,15.,if j==0||j==5{11.}else{14.}),if active{OR}else{DIM},1.4,if j==3{7.}else{3.},None);
 if j==0{p.rect(Rect::new(bx+4.,by+14.,8.,1.),DIM,0.);}else{
 for k in 0..=j%3{p.rect(Rect::new(bx+3.,by+3.+k as f32*3.,9.,1.),c,0.);}}
 txt(p,x+50.,yy+27.,s,15.,if j==7&&!v.achievements_enabled{DIM}else{c},active);hit(p,6200+j as u32,x+8.,yy,193.,44.);
 }
 p.rect(Rect::new(x+17.,y+473.,176.,1.),LINE,0.);
 let gpu=short(p,v.status.specs.as_str().split(['·','|']).next().unwrap_or("").trim_start_matches("NVIDIA "),175.,12.);
 txt(p,x+18.,y+497.,if gpu.is_empty(){"LMB  0.8.1"}else{&gpu},12.,FG,true);
 let cpu=short(p,larp_settings_core::profiles::cpu_title(),176.,12.);txt(p,x+18.,y+518.,&cpu,12.,DIM,true);
 txt(p,x+18.,y+539.,&format!("VRAM {:.1} / {:.1} {}",v.status.vram_used_gb,v.status.vram_total_gb,lang("ГБ","GB")),12.,DIM,true);
 let title=if !v.query.as_str().is_empty(){lang("Результаты поиска","Search results")}else if v.page==2{lang("DLSS и генерация кадров","DLSS & frame generation")}else{pages[v.page]};
 txt(p,left,y+98.,title,20.,FG,true);let n=v.rows.len();right(p,rr,y+96.,&format!("{} / {}",(v.focus+1).min(n),n),12.,DIM);
 if v.page==5&&v.query.as_str().is_empty(){
 p.rect(Rect::new(rr-253.,y+73.,182.,33.),OR.with_alpha(12),14.);
 txt(p,rr-241.,y+95.,if v.keys{lang("К настройкам","Settings")}else{lang("Назначения клавиш","Key bindings")},14.,OR,true);hit(p,6500,rr-253.,y+70.,182.,38.);
 }
 let wanted=v.query.as_str().trim().to_lowercase();
 let key_matches=|j:usize|{let(k,ru,en)=larp_settings_core::profiles::KEYS[j];[k,ru,en,v.binds[j].as_str()].iter().any(|v|v.to_lowercase().contains(&wanted))};
 let nkeys=if wanted.is_empty(){40}else{(0..40).filter(|j|key_matches(*j)).count()};
 if v.keys||(!wanted.is_empty()&&nkeys>0&&(n==0||larp_settings_core::profiles::KEYS.iter().any(|(k,ru,en)|[*k,*ru,*en].iter().any(|x|x.to_lowercase()==wanted)))){
 let current=v.key_page.min(nkeys.saturating_sub(1)/10);
 for (pos,(j,(_,ru,en))) in larp_settings_core::profiles::KEYS.iter().enumerate().filter(|(j,_)|wanted.is_empty()||key_matches(*j)).skip(current*10).take(10).enumerate(){
 let yy=y+115.+pos as f32*42.;let active=v.waiting==Some(j);
 if active{p.rect(Rect::new(left-8.,yy,576.,41.),OR.with_alpha(15),8.)}
 txt(p,left,yy+26.,lang(ru,en),15.,FG,false);
 right(p,rr,yy+26.,if active{lang("Нажми клавишу","Press a key")}else{v.binds[j].as_str()},14.,OR);
 p.rect(Rect::new(left,yy+41.,558.,1.),LINE,0.);hit(p,6510+j as u32,left,yy,558.,42.);
 }
 txt(p,left,y+568.,if v.failed{lang("Не удалось сохранить","Save failed")}else{lang("Изменить назначение — щелчок по строке","Click an action to rebind")},14.,FG,false);
 txt(p,left,y+592.,lang("Радио    Q / E · станции    Колёсико · разделы","Radio    Q / E · stations    Wheel · categories"),13.,DIM,false);
 right(p,rr,y+571.,&format!("‹    {} / {}    ›",current+1,nkeys.div_ceil(10)),17.,OR);hit(p,6501,rr-90.,y+541.,46.,50.);hit(p,6502,rr-44.,y+541.,55.,50.);
 txt(p,x+20.,y+639.,lang("Esc   Назад     ·     Колёсико   Страница","Esc   Back     ·     Wheel   Page"),13.,DIM,false);
 }else{
 let first=v.focus.saturating_sub(8).min(n.saturating_sub(10));
 if n>10{let bar=4200./n as f32;p.rect(Rect::new(rr+18.,y+114.,3.,420.),LINE,2.);p.rect(Rect::new(rr+18.,y+114.+420.*first as f32/n as f32,3.,bar),OR,2.);}
 for (j,&id) in v.rows.as_slice().iter().enumerate().skip(first).take(10){
 let yy=y+114.+(j-first)as f32*42.;let cy=yy+21.;
 let row=Rect::new(left-10.,yy,578.,42.);let node=node::ROW_BASE+id.index()as u32;
 let active=j==v.focus||v.hover==Some(j);
 if active{p.rect(row,WHITE.with_alpha(4),10.)}else{p.rect(Rect::new(left,yy+41.,558.,1.),LINE,0.);}
 let spec=id.spec();let enabled=!v.locked.contains(id)&&row_disabled_reason(&v.settings,id).is_none();
 let color=if enabled{FG}else{DIM};
 let label_width=p.measure(spec.label,ty(15.,true),false).min(334.);
 let mut limit=rr-left-20.;
 p.hit(node,Part::Label,row);
 match spec.control {
 Control::Toggle=>{let on=v.settings.is_on(id);let r=Rect::new(rr-34.,cy-10.,34.,20.);p.rect(r,if on&&enabled{OR}else{WHITE.with_alpha(65)},10.);p.rect(Rect::new(rr-if on{17.}else{31.},cy-7.,14.,14.),if on&&enabled{Rgba::hex(0x141519)}else{FG},7.);if enabled{hit_toggle(p,node,row)}limit-=42.;}
 Control::Choice|Control::Slider=>{
 let choices=spec.options;let display=choices.iter().all(|s|!s.is_empty())&&choices.len()<=7&&choices.len()>1&&id!=SettingId::GraphicsPreset;
 let total=if display{choices.iter().map(|s|p.measure(s,ty(13.,true),false)+18.).sum::<f32>()}else{9999.};
 if total+label_width+20.<=558.{
 limit-=total;let mut pos=rr-total;
 for (ix,opt) in choices.iter().enumerate(){let width=p.measure(opt,ty(13.,true),false)+18.;let checked=v.settings.get(id)as usize==ix;let r=Rect::new(pos,cy-14.,width-2.,28.);
 if checked{p.rect(r,OR.with_alpha(13),14.);}txt(p,pos+8.,cy+5.,opt,13.,if checked&&enabled{OR}else{DIM},true);
 if enabled{hit(p,10000+id.index() as u32*32+ix as u32,pos,yy,width,42.)}pos+=width;}
 }else{
 let raw=value_label(v,id);let val=short(p,if raw.is_empty(){"Auto"}else{raw},174.,14.);let width=p.measure(&val,ty(14.,true),false)+58.;limit-=width;
 right(p,rr-25.,cy+5.,&val,14.,color);
 let xx=rr-width;p.shape(Rect::new(xx,cy-5.,7.,10.),Shape::TriangleLeft,OR);
 p.shape(Rect::new(rr-8.,cy-5.,7.,10.),Shape::TriangleRight,OR);
 if enabled{p.hit(node,Part::StepLeft,Rect::new(xx-6.,yy,width*0.5+6.,42.));p.hit(node,Part::StepRight,Rect::new(xx+width*0.5,yy,width*0.5+6.,42.));}
 if matches!(spec.control,Control::Slider)&&width<145.&&label_width<248.{
 let sx=xx-150.;limit-=150.;p.rect(Rect::new(sx,cy-2.,130.,4.),WHITE.with_alpha(48),2.);
 let fill=130.*v.settings.get(id)as f32/choices.len().saturating_sub(1).max(1)as f32;
 p.rect(Rect::new(sx,cy-2.,fill.max(1.),4.),OR,2.);p.rect(Rect::new(sx+fill-6.,cy-6.,12.,12.),FG,6.);
 if enabled{for ix in 0..choices.len().min(128){let gap=130./choices.len()as f32;hit(p,20000+id.index()as u32*128+ix as u32,sx+gap*ix as f32,yy,gap,42.);}}}
 }}
 }
 let name=short(p,spec.label,limit-10.,15.);let lw=p.text(&name,left,cy+5.,ty(15.,active),color,false);
 if v.pending.contains(id)||v.truth.involves(id){p.rect(Rect::new(left+lw+5.,cy-2.,5.,5.),OR,3.);}
 }
 p.rect(Rect::new(left-8.,y+536.,574.,1.),LINE,0.);
 if let Some(id)=v.rows.as_slice().get(v.focus){
 let spec=id.spec();let title=short(p,spec.label,340.,14.);txt(p,left,y+556.,&title,14.,FG,true);
 let hint=if v.locked.contains(*id){v.lock_reasons[id.index()].map(|r|r.label()).unwrap_or("Locked")}else if v.pending.contains(*id){"Restart needed"}else if v.effective[id.index()]==When::Start{"Restart"}else{"Live"};
 right(p,rr,y+556.,hint,12.,OR);
 let info=if *id==SettingId::FgCamera{lang("Расчёт движения камеры для промежуточных кадров. После перезапуска.","Camera motion for generated frames. Requires a restart.")}else{spec.blurb[0]};
 let mut line=String::new();let mut b=y+576.;
 for word in tr(info).split_whitespace(){if p.measure(&format!("{line} {word}"),ty(13.,false),false)>548.{txt(p,left,b,&line,13.,DIM,false);b+=17.;line.clear();if b>y+599.{break}}if !line.is_empty(){line.push(' ')}line.push_str(word);}
 if b<=y+599.{txt(p,left,b,&line,13.,DIM,false)}
 }
 p.rect(Rect::new(x,y+612.,820.,1.),LINE,0.);
 txt(p,x+20.,y+639.,lang("Tab   Раздел      ↑ ↓   Выбор      ← →   Изменить      Esc   Закрыть","Tab   Section      ↑ ↓   Select      ← →   Change      Esc   Close"),12.,DIM,false);
 if v.focus>=n{
 let k=v.focus-n;let s=match k{0=>lang("Экспорт пресета","Export preset"),1=>lang("Отчёт об ошибке","Bug report"),_=>lang("Выход из игры","Exit game")};
 p.rect(Rect::new(left-10.,y+537.,570.,71.),Rgba::hex(0x17181a),6.);txt(p,left,y+579.,s,16.,OR,true);right(p,rr,y+579.,"Enter",14.,FG);
 }
 if v.truth.first_fix().is_some(){right(p,rr-150.,y+639.,lang("Исправить","Fix"),13.,OR);hit(p,node::FIX,rr-255.,y+616.,106.,36.);}
 right(p,rr,y+639.,lang("Сбросить пункт","Reset item"),13.,DIM);hit(p,6106,rr-134.,y+616.,142.,36.);
 }
 if v.popup{
 p.rect(card,Rgba::hex(0x000000).with_alpha(130),14.);p.hit(node::SHEET,Part::Button,card);
 let names=&v.saved_presets; let h=if v.naming!=0{178.}else{94.+36.*names.iter().filter(|n|n.is_some()).count() as f32};
 p.rect(Rect::new(x+210.,y+58.,352.,h),Rgba::hex(0x1b1c20),12.);
 txt(p,x+226.,y+86.,lang("Мои пресеты","My presets"),17.,FG,true);
 if v.naming!=0{
 let s=short(p,&format!("{}  {}{}",if v.naming==1{lang("Название","Name")}else{lang("Удалить","Delete")},v.draft.as_str(),if v.naming==1{"|"}else{"?"}),308.,15.);
 txt(p,x+228.,y+131.,&s,15.,FG,true);
 if v.failed{txt(p,x+228.,y+156.,lang("Проверь имя и доступ к файлу","Check name and file access"),13.,OR,true);}
 txt(p,x+233.,y+203.,lang("Отмена","Cancel"),15.,DIM,true);hit(p,6112,x+225.,y+182.,130.,40.);
 txt(p,x+413.,y+203.,if v.naming==1{lang("Сохранить","Save")}else{lang("Удалить","Delete")},15.,OR,true);hit(p,6111,x+390.,y+182.,140.,40.);
 }else{
 for (ix,n) in names.iter().enumerate(){if let Some(n)=n{
 let yy=y+99.+ix as f32*36.;let label=short(p,n.as_str(),302.,14.);
 let active=n.as_str()==v.profile.as_str(); if active{p.rect(Rect::new(x+220.,yy,332.,34.),OR.with_alpha(42),8.);}
 txt(p,x+234.,yy+23.,&label,14.,if active{OR}else{FG},true);hit(p,6400+ix as u32,x+220.,yy,282.,34.);txt(p,x+522.,yy+23.,"×",18.,DIM,true);hit(p,6450+ix as u32,x+504.,yy,46.,34.);
 }}
 txt(p,x+230.,y+h+40.,lang("+ Сохранить как…","+ Save as…"),14.,OR,true);hit(p,6110,x+220.,y+h+15.,330.,34.);
 }
 }
 p.pop_clip();p.set_opacity(1.);p.s=old;
}
fn hit_toggle(p:&mut Painter,n:u32,r:Rect){p.hit(n,Part::Toggle,r);}

pub(super) fn banner(p:&mut Painter,v:&View,b:&PrewarmView){
 let old=p.s;let fw=p.full_w()*old;let fh=p.full_h()*old;p.s=(fw/550.).min(fh/450.).min(1.);
 let big=v.hud_vis>0.01&&v.hud_morph>0.5;let lower=v.hud_vis>0.01&&v.bottom;
 let w=if big{410.}else{494.};let x=if big{fw/p.s-422.}else{(fw/p.s-w)/2.};
 let y=if big{340.}else if lower{fh/p.s-78.}else if v.hud_vis>0.01{34.}else{12.};
 p.set_opacity(b.level);p.rect(Rect::new(x,y,w,42.),Rgba::hex(0x101215).with_alpha(204),8.);
 brand(p,x+12.,y+10.,0.65);
 let title=short(p,b.title.as_str(),w-210.,13.);txt(p,x+38.,y+21.,&title,13.,FG,true);
 let number=if b.of>0{format!("{} / {}   {:.0}%",b.made,b.of,b.fill*100.)}else{format!("{}",b.made)};
 right(p,x+w-12.,y+21.,&number,13.,OR);p.rect(Rect::new(x+12.,y+30.,w-24.,3.),LINE,2.);
 if b.fill>0.{p.rect(Rect::new(x+12.,y+30.,(w-24.)*b.fill.min(1.),3.),OR,2.);}
 p.set_opacity(1.);p.s=old;
}
