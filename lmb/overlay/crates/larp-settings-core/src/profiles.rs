//! Shared local presets. Only managed files participate in auto-save.
use crate::toml::{LmbDoc,save_atomic};
use std::{path::{Path,PathBuf},io,fs};
pub const VP:&str="vp_profile";
pub fn current(d:&LmbDoc)->&str{d.get("meta",VP).and_then(|v|v.as_str()).unwrap_or("")}
fn valid(n:&str)->bool { !n.trim().is_empty() && n.len()<=72 && !n.chars().any(|c|c.is_control()||"/\\:*?\"<>|".contains(c)) }
fn file(root:&Path,n:&str)->io::Result<PathBuf>{
 if !valid(n){return Err(io::Error::other("Некорректное имя пресета"))}
 let dir=root.join("presets");
 if dir.is_symlink()||dir.exists()&&!dir.canonicalize()?.starts_with(root.canonicalize()?){return Err(io::Error::other("Неверная папка пресетов"))}
 let file=dir.join(format!("vp-{n}.toml"));
 if file.is_symlink(){return Err(io::Error::other("Ссылка вместо пресета"))}
 Ok(file)
}
pub fn read(root:&Path,n:&str)->io::Result<LmbDoc>{
 let path=file(root,n)?;
 let (d,issues)=LmbDoc::parse_with_issues(&fs::read_to_string(path)?);
 if !issues.is_empty() || d.get("meta","name").and_then(|v|v.as_str())!=Some(n)||current(&d)!=n{return Err(io::Error::other("Чужой или повреждённый пресет"))}
 Ok(d)
}
pub fn names(root:&Path)->Vec<String>{
 let mut out=Vec::new();
 if let Ok(files)=fs::read_dir(root.join("presets")){for en in files.flatten(){
 let file=en.file_name();let Some(n)=file.to_str().and_then(|s|s.strip_prefix("vp-")).and_then(|s|s.strip_suffix(".toml")) else{continue};
 if read(root,n).is_ok(){out.push(n.to_owned())}
 }}
 out.sort();out
}
fn sections(d:&LmbDoc)->LmbDoc{
 let mut copy=LmbDoc::new();
 for sec in ["graphics","display","controls","controls.bindings","raw_block","game"] {
 for (k,v) in d.section(sec){if !matches!(k,"monitor"|"shader_replace"|"mfg_unlocker"){copy.set(sec,k,v.clone())}}
 }
 if let Some(v)=d.get("meta","console"){copy.set("meta","console",v.clone())}
 copy
}
pub fn apply(dst:&mut LmbDoc,d:&LmbDoc){
 let sub=sections(d);
 let clean=sections(dst);
 for (path,k,_) in clean.entries(){dst.remove(&path.join("."),k);}
 for (path,k,v) in sub.entries(){dst.set(&path.join("."),k,v.clone())}
 dst.set("meta",VP,current(d));dst.set("meta","profile","custom");
}
pub fn save(root:&Path,n:&str,src:&LmbDoc,new:bool)->io::Result<()>{
 let path=file(root,n)?;
 let mut d=sections(src);d.set("meta","name",n);d.set("meta",VP,n);
 if new{
 fs::create_dir_all(path.parent().unwrap())?;
 if path.exists(){return Err(io::Error::other("Имя уже занято"))}
 }else if read(root,n)?==d{return Ok(())}
 save_atomic(path,&d)
}
pub fn sync(root:&Path,d:&LmbDoc)->io::Result<()>{
 let n=current(d);if !n.is_empty(){save(root,n,d,false)?} Ok(())
}
pub fn delete(root:&Path,n:&str)->io::Result<()>{
 read(root,n)?;fs::remove_file(file(root,n)?)
}
pub fn language()->String{
 let path=std::env::current_exe().ok().and_then(|p|p.parent().map(|d|if d.ends_with("bin"){d.parent().unwrap_or(d)}else{d}.join("vp-language.txt")));
 path.and_then(|p|fs::read_to_string(p).ok()).unwrap_or_else(||"ru".into())
}
pub fn langfile()->Option<PathBuf>{let p=std::env::current_exe().ok()?;let d=p.parent()?;Some(if d.ends_with("bin"){d.parent().unwrap_or(d)}else{d}.join("vp-language.txt"))}
pub fn cpu_title()->&'static str{
 static NAME:std::sync::OnceLock<String>=std::sync::OnceLock::new();
 NAME.get_or_init(||{
 #[cfg(target_arch="x86_64")]{
 let mut bytes=Vec::new();
 for n in 0x80000002..=0x80000004{let c=std::arch::x86_64::__cpuid(n);for w in [c.eax,c.ebx,c.ecx,c.edx]{bytes.extend(w.to_le_bytes());}}
 String::from_utf8_lossy(&bytes).trim_matches(char::from(0)).trim().replace("(R)","").replace("(TM)","").replace("Intel ","").replace("AMD ","").split('@').next().unwrap_or("").trim().to_owned()
 }
 #[cfg(not(target_arch="x86_64"))]{"CPU".into()}
 })
}

pub const KEYS:&[(&str,&str,&str)]=&[
("sprint","Бег","Sprint"),("jump","Прыжок","Jump"),("crouch","Присесть","Crouch"),("reload","Перезарядка","Reload"),("confirm","Подтвердить","Confirm"),("cancel","Назад","Back"),("enter_vehicle","Сесть в машину","Enter vehicle"),("interact","Взаимодействие","Interact"),("map","Карта","Map"),("radio_wheel","Меню радио","Radio menu"),
("move_up","Вперёд","Forward"),("move_down","Назад пешком","Move back"),("move_left","Влево","Left"),("move_right","Вправо","Right"),("weapon_wheel","Выбор оружия","Weapons"),("cover","Укрытие","Cover"),("look_behind","Оглянуться","Look behind"),("focus","Фокус","Focus"),("view","Вид камеры","View"),("menu","Меню","Menu"),
("pause","Пауза","Pause"),("dpad_up","Крестовина вверх","D-pad up"),("dpad_down","Крестовина вниз","D-pad down"),("dpad_left","Крестовина влево","D-pad left"),("dpad_right","Крестовина вправо","D-pad right"),("handbrake","Ручной тормоз","Handbrake"),("headlights","Фары","Headlights"),("horn","Сигнал","Horn"),("right_stick_mouse","Мышь как правый стик","Mouse as right stick"),("walk","Ходьба","Walk"),
("flight_throttle_up","Тяга +","Throttle up"),("flight_throttle_down","Тяга −","Throttle down"),("flight_yaw_left","Рыскание влево","Yaw left"),("flight_yaw_right","Рыскание вправо","Yaw right"),("flight_pitch_up","Нос вверх","Pitch up"),("flight_pitch_down","Нос вниз","Pitch down"),("flight_roll_left","Крен влево","Roll left"),("flight_roll_right","Крен вправо","Roll right"),("flight_fire","Огонь в полёте","Fire in flight"),("flight_gear","Шасси","Landing gear")];
pub fn keyname(code:u32)->Option<String>{
 let s=match code{0x41..=0x5a|0x30..=0x39=>return char::from_u32(code).map(|c|c.to_string()),8=>"Backspace",9=>"Tab",13=>"Enter",16|160|161=>"Shift",17|162|163=>"Ctrl",18|164|165=>"Alt",20=>"CapsLock",32=>"Space",37=>"Left",38=>"Up",39=>"Right",40=>"Down",46=>"none",1=>"Mouse1",2=>"Mouse2",4=>"Mouse3",5=>"Mouse4",6=>"Mouse5",_=>return None};
 Some(s.into())
}
pub fn key_list(doc:&LmbDoc)->Vec<String>{KEYS.iter().map(|(k,_,_)|doc.get("controls.bindings",k).and_then(|v|v.as_str()).unwrap_or("—").to_owned()).collect()}
