//! Named snapshots of the options editable here, separate from the window theme.
use super::*;
use super::super::experiments;
use super::super::{file, read_ini as read_settings, save_ini as save};
use larp_game::settings::Target;
use std::path::{Path,PathBuf};
use std::io::{self, Error};
use std::fmt::Write as _;

const SPLIT: &str = "\n[bindings]\n";
fn home() -> io::Result<PathBuf> {
    Ok(PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or_else(|| Error::other("Нет папки профиля"))?)
        .join("VodkaPC-Continued").join("presets"))
}
fn location(folder: &Path, name: &str) -> io::Result<PathBuf> {
    if name.is_empty() || name.trim()!=name || name.chars().count()>40 || name.chars().any(char::is_control) {
        return Err(Error::other("Название профиля должно содержать от 1 до 40 символов"));
    }
    // Keep the original naming and validation rules in the standalone menu.
    if !linked() && (name.chars().count()>24 || !name.chars().all(|c|c.is_alphanumeric()||" _-().+".contains(c))) {
        return Err(Error::other("Название до 24 символов. Используй буквы, цифры и пробелы."));
    }
    let lower=name.to_lowercase();
    let stem=if name.chars().all(|c| c.is_alphanumeric() || " _-().+".contains(c)){
        lower
    }else{
        if lower.len()>120 {return Err(Error::other("Слишком длинное имя профиля"));}
        let mut encoded=String::from("~");
        for byte in lower.bytes(){let _=write!(encoded,"{byte:02x}");}
        encoded
    };
    Ok(folder.join(format!("p-{stem}.vpc")))
}

// Keep desktop profiles and runner files separate from the stock launch path.
// Only the patched launcher may opt its child process into the shared protocol.
pub(super) fn linked() -> bool {
    static LINK: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *LINK.get_or_init(|| std::env::var("VODKA_PROFILE_SYNC").as_deref()==Ok("1")
        && home().is_ok_and(|dir|dir.parent().is_some_and(|p|p.join("sync-v1.enabled").is_file())))
}

fn notify(folder:&Path,action:&str,name:&str) -> io::Result<()> {
    let dir=folder.parent().ok_or_else(|| Error::other("Нет папки профилей"))?;
    let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
        .map_err(Error::other)?.as_nanos().to_string();
    let request=dir.join("sync-request.txt");
    if action=="DELETE" {
        save(&dir.join(format!("sync-delete-{stamp}.txt")),None,name)?;
    }
    save(&request,read_settings(&request)?.as_deref(),&format!("{stamp}\t{action}\t{name}"))
}

// Only refresh values that the launcher actually changed. A VPC-only setting,
// an unavailable option or an invalid value must not reset adjacent controls.
pub(super) fn read_live(s:&mut State) -> io::Result<bool> {
    let Some(text)=read_settings(&s.path)? else{return Ok(false)};
    if text.is_empty() || text==s.file.text(){return Ok(false)}
    let pending=file::File::parse(&text);
    if pending.strays().next().is_some(){return Ok(false)}
    let previous=s.file.entries().map(|e|e.key).collect::<std::collections::HashSet<_>>();
    let entries=pending.entries().map(|e|(e.key,e.value)).collect::<std::collections::HashMap<_,_>>();
    let mut changes=Vec::new();
    for (i,o) in s.opts.iter().enumerate(){
        let def=o.def;
        if o.env.is_some()||def.at_launch()||def.ini_only(){continue}
        let value=match entries.get(def.key){
            Some(v)=>*v,
            None if previous.contains(def.key)=>"default",
            None=>continue,
        };
        let Some(to)=super::super::parse(def,value) else{continue};
        if o.wanted!=to && !hidden(def,index(to)){
            changes.push((i,to,o.text(o.wanted)));
        }
    }
    let changed=!changes.is_empty();
    s.file=pending;
    for (i,to,was) in changes {apply_saved_choice(s,i,to,was)}
    Ok(changed)
}

fn names(folder: &Path) -> Vec<String> {
    let mut list=Vec::new();
    if let Ok(files)=std::fs::read_dir(folder) {
        for entry in files.flatten() {
            let path=entry.path();
            if path.extension().and_then(|s|s.to_str())!=Some("vpc") {continue}
            if let Ok(Some(text))=read_settings(&path)
                && let Some(title)=text.lines().next().and_then(|l|l.strip_prefix("VPC1 "))
                && location(folder,title).as_ref().ok()==Some(&path) {
                list.push(title.to_string());
            }
        }
    }
    list.sort_by_key(|name|name.to_lowercase());
    list
}
pub(super) fn list() -> String {
    let Ok(folder)=home() else {return "PRESETS\t".to_owned()};
    let selected=read_settings(&folder.join("selected.txt")).ok().flatten().unwrap_or_default();
    let names=names(&folder);
    let active=if names.contains(&selected){&selected}else{""};
    format!("PRESETS\t{active}\t{}",names.join("\t"))
}
// The launcher omits lamp filtering from its portable profile format.
// Our VPC files can keep it without adding keys to those profiles.
pub(super) fn portable(def: &larp_game::settings::Setting) -> bool {
    (def.in_profiles() || def.target == Target::ShadowSmoothing) && !modern::local_design(def.key)
}
fn snapshot(s:&State,name:&str) -> io::Result<String> {
    let mut out=format!("VPC1 {name}\nmenu_key={}\n",modern::configured_hotkey());
    for o in &s.opts {
        if !portable(o.def) || o.env.is_some() || o.def.at_launch() || (o.def.ini_only()&&o.def.target!=Target::FrameWarp) {continue}
        let value=o.wanted.map_or("default",|i|o.def.choices[i].text);
        let _=writeln!(out,"{}={value}",o.def.key);
    }
    out.push_str(&experiments::preset()?);
    out.push_str(SPLIT);
    if let Some(keys)=mnk::preset_keys() {
        out.push_str(&keys);
        if !has_layout(&keys) {
            let _=writeln!(out,"\nAutoPadLayout = {}",u8::from(mnk::auto_pad_layout_enabled()));
        }
    }
    Ok(out)
}
fn has_layout(text:&str)->bool{
    text.lines().any(|line|line.split_once('=').is_some_and(|(key,_)|
        key.trim().eq_ignore_ascii_case("AutoPadLayout")||key.trim().eq_ignore_ascii_case("auto_pad_layout")))
}
// Use the same transaction for direct edits and a profile restore. F1..F4
// and F10 are shared with the launcher. Keep custom keys in the VPC header.
pub(super) fn set_menu_binding(s:&mut State,vk:u8) -> io::Result<()> {
    let dir=home()?;
    std::fs::create_dir_all(&dir)?;
    let choice=format!("VPC1 Shortcut\nmenu_key={vk}{SPLIT}");
    restore(s,&choice,"Shortcut",&dir).map(|_|())
}

fn restore(s:&mut State, text:&str, name:&str,folder:&Path) -> io::Result<usize> {
    let invalid=||Error::other("Файл пресета повреждён");
    let (opts,keys)=text.split_once(SPLIT).ok_or_else(invalid)?;
    let mut lines=opts.lines();
    if lines.next()!=Some(format!("VPC1 {name}").as_str()) {return Err(invalid())}
    let header_key=lines.next().and_then(|line|line.strip_prefix("menu_key="))
        .and_then(|key|key.parse::<u8>().ok()).filter(|&k|modern::valid_key(k)).ok_or_else(invalid)?;
    let previous=read_settings(&s.path)?;
    let mut pending=file::File::parse(&previous.clone().unwrap_or_else(||s.file.text()));
    let mut changes=Vec::new();
    let mut skipped=0;
    // Older presets only have the numeric VK in the header. Newer profiles
    // may also have an explicit F1..F4 or F10 binding from the launcher.
    let menu=s.opts.iter().find(|o|o.def.key=="menu_key").ok_or_else(invalid)?;
    let explicit=lines.clone().find_map(|line|line.strip_prefix("menu_key="))
        .and_then(|v|menu.def.choices.iter().find(|c|c.text==v));
    let hotkey=explicit.map_or(header_key,|choice|choice.value as u8);
    let native=menu.def.choices.iter().find(|c|c.value as u8==hotkey);
    let menu_line=format!("menu_key={}",native.map_or("default",|c|c.text));
    let mut launch=experiments::Edit::open()?;
    for line in lines.filter(|line|!line.starts_with("menu_key=")).chain(std::iter::once(menu_line.as_str())) {
        let (key,value)=line.split_once('=').ok_or_else(invalid)?;
        if key.starts_with("LARP_") || key.starts_with("VODKA_"){
            if !launch.import(key,value){skipped+=1;}
            continue;
        }
        let Some((i,o))=s.opts.iter().enumerate().find(|(_,o)|o.def.key==key) else {skipped+=1;continue};
        if !portable(o.def) || o.env.is_some() || o.def.at_launch() || (o.def.ini_only()&&o.def.target!=Target::FrameWarp){skipped+=1;continue}
        if o.def.target==Target::FrameWarp && value=="on" && larp_gpu::framewarp::latewarp_dll_path().is_none(){
            skipped+=1;continue;
        }
        let to=if value=="default" {None}
            else if let Some(n)=o.def.choices.iter().position(|v|v.text==value){Some(n)}
            else {skipped+=1;continue};
        if o.wanted==to {continue}
        if hidden(o.def,index(to)){skipped+=1;continue}
        pending.set(o.def.key,value,o.def.page);
        changes.push((i,to,o.text(o.wanted)));
    }
    let oldkeys=mnk::preset_keys();
    let merged;
    let keys=if !keys.is_empty()&&!has_layout(keys)&&oldkeys.as_deref().is_some_and(has_layout){
        merged=format!("{keys}\nAutoPadLayout = {}\n",u8::from(mnk::auto_pad_layout_enabled()));
        &merged[..]
    }else{keys};
    let key_changed=!keys.is_empty() && !oldkeys.as_deref().is_some_and(|old|mnk::same_preset_keys(old,keys));
    if key_changed && oldkeys.is_none() {skipped+=1;}
    let key_changed=key_changed && oldkeys.is_some();
    let updated=pending.text();
    let key_path=folder.parent().ok_or_else(invalid)?.join("menu-key.txt");
    let key_before=read_settings(&key_path)?;
    let new_key=hotkey.to_string();
    let menu_changed=hotkey!=modern::stored_hotkey();
    // Commit files before publishing live changes. On a conflict restore only
    // the versions we wrote, never a later launcher edit.
    let launch_changed=launch.commit()?;
    if menu_changed && let Err(e)=save(&key_path,key_before.as_deref(),&new_key){
        if launch_changed {launch.rollback()?}
        return Err(e);
    }
    let result=(||->io::Result<()>{
        if !changes.is_empty(){save(&s.path,previous.as_deref(),&updated)?}
        if key_changed && let Err(e)=mnk::load_preset_keys(oldkeys.as_deref().unwrap_or_default(),keys){
            if !changes.is_empty(){save(&s.path,Some(&updated),&previous.unwrap_or_else(||s.file.text()))?}
            return Err(Error::other(format!("Ошибка управления: {e}")));
        }
        Ok(())
    })();
    if let Err(e)=result {
        if launch_changed {launch.rollback()?}
        if menu_changed {save(&key_path,Some(&new_key),key_before.as_deref().unwrap_or("121"))?}
        return Err(e);
    }
    if menu_changed {modern::set_saved_key(hotkey)}
    s.file=pending;
    for (i,to,was) in changes {apply_saved_choice(s,i,to,was)}
    Ok(skipped)
}
// Compare the saved requests with editable values, not the current driver status.
// Use snapshot() and restore() for the same exclusions, validation and rollback
// as full presets. The UI can send only IDs from the version it displayed.
struct Difference {
    id:String, row:String, key:String, before:String, saved:String,
    codes:Option<(usize,usize)>, binding:bool,
}
fn binding_id(key:&str)->String{
    let key=key.trim().to_ascii_lowercase();
    match key.as_str() {
        "auto_pad_layout" => "autopadlayout".into(),
        "gas_rise_ms" => "gasrisems".into(),
        "gas_fall_ms" => "gasfallms".into(),
        _ => key,
    }
}
fn binding_pair(line:&str)->Option<(&str,&str)>{
    let (key,value)=line.trim_start_matches('\u{feff}').split('#').next()?.split_once('=')?;
    Some((key.trim(),value.trim()))
}
fn control_id(key:&str)->String{
    let row=keyboard_rows().into_iter().position(|row|{
        let name=match row{
            ControlRow::AimSensitivity=>"AimSensitivity",ControlRow::StickSensitivity=>"Sensitivity",
            ControlRow::InvertY=>"InvertY",ControlRow::SprintMode=>"SprintMode",
            ControlRow::GasRamp=>"GasRiseMs",
            ControlRow::KeyboardDriving=>"KeyboardDriving",ControlRow::VehicleAutoCenter=>"VehicleAutoCenter",
            ControlRow::AircraftBumperYaw=>"AircraftBumperYaw",
            ControlRow::AircraftTenkeyless=>"AircraftTenkeyless",
            ControlRow::NativeActions=>"NativeActions",ControlRow::WheelWeaponSwitch=>"WheelWeaponSwitch",
            ControlRow::AutoPadLayout=>"AutoPadLayout",ControlRow::PromptStyle=>"Prompts",
            ControlRow::Bind(n)=>mnk::CONTROLS[n].key,ControlRow::ResetDefaults=>return false,
        };
        name.eq_ignore_ascii_case(key)
    });
    row.map(|i|format!("c{i}")).unwrap_or_default()
}
fn differences(s:&State,folder:&Path,name:&str)->io::Result<(u64,Vec<Difference>)>{
    use std::hash::{Hash,Hasher};
    let invalid=||Error::other("Файл пресета повреждён");
    let file=read_settings(&location(folder,name)?)?.ok_or_else(invalid)?;
    let saved=file.replace("\r\n","\n");
    let now=snapshot(s,name)?.replace("\r\n","\n");
    let (options,keys)=saved.split_once(SPLIT).ok_or_else(invalid)?;
    let (current,bindings)=now.split_once(SPLIT).ok_or_else(invalid)?;
    if options.lines().next()!=Some(format!("VPC1 {name}").as_str()){return Err(invalid())}
    let mut stamp=std::collections::hash_map::DefaultHasher::new();
    saved.hash(&mut stamp);now.hash(&mut stamp);
    let mut diff=Vec::new();
    let mut values=std::collections::HashMap::new();
    for (number,line) in options.lines().skip(1).enumerate(){
        let (key,val)=line.split_once('=').ok_or_else(invalid)?;
        // Native 0.9.1 stores a second, textual menu_key. Compare the effective
        // shortcut only once, using the numeric VPC header.
        if number>0 && key=="menu_key" {continue}
        if values.insert(key,val).is_some(){return Err(invalid())}
    }
    for (number,line) in current.lines().skip(1).enumerate(){
        let Some((key,a))=line.split_once('=') else{continue};
        if number>0 && key=="menu_key" {continue}
        let Some(&b)=values.get(key) else{continue};
        if a==b{continue}
        let (row,codes)=if key=="menu_key"{
            if !b.parse::<u8>().is_ok_and(modern::valid_key){continue}
            ("ui6".to_owned(),None)
        }else if let Some((i,first,second))=experiments::comparison(key,a,b){
            (format!("x{i}"),Some((first,second)))
        }else if let Some((i,opt))=s.opts.iter().enumerate().find(|(_,o)|o.def.key==key){
            let def=opt.def;
            let number=|raw:&str|if raw=="default"{Some(0)}else{def.choices.iter().position(|c|c.text==raw).map(|p|p+1)};
            let (Some(first),Some(second))=(number(a),number(b))else{continue};
            if hidden(def,second)|| (def.target==Target::FrameWarp&&b=="on"&&larp_gpu::framewarp::latewarp_dll_path().is_none()){continue}
            (format!("g{i}"),Some((first,second)))
        }else{continue};
        diff.push(Difference{id:row.clone(),row,key:key.into(),before:a.into(),saved:b.into(),codes,binding:false});
    }
    if !bindings.is_empty(){
        let local:std::collections::HashMap<_,_>=bindings.lines().filter_map(binding_pair)
            .map(|(k,v)|(binding_id(k),v)).collect();
        let mut seen=std::collections::HashSet::new();
        for (k,v) in keys.lines().filter_map(binding_pair){
            let key=binding_id(k);
            if key=="enabled"||key.is_empty()||!key.bytes().all(|c|c.is_ascii_alphanumeric()||c==b'_'){continue}
            if !seen.insert(key.clone()){return Err(invalid())}
            let current=local.get(&key).copied().unwrap_or("");
            if current.eq_ignore_ascii_case(v){continue}
            diff.push(Difference{id:format!("k_{key}"),row:control_id(&key),key:k.into(),before:current.into(),saved:v.into(),codes:None,binding:true});
        }
    }
    Ok((stamp.finish(),diff))
}
pub(super) fn describe(s:&State,out:&mut String){
    if linked(){return;}
    let Ok(folder)=home()else{return};
    let Ok(Some(active))=read_settings(&folder.join("selected.txt"))else{return};
    let name=active.trim();
    if name.is_empty(){return}
    let Ok((stamp,changes))=differences(s,&folder,name)else{return};
    let _=writeln!(out,"COMPARE\t{name}\t{stamp}");
    let safe=|v:&str|v.replace(['\r','\n','\t']," ");
    for d in changes{
        let (a,b)=d.codes.map_or((-1,-1),|(a,b)|(a as i32,b as i32));
        let _=writeln!(out,"DIFF\t{}\t{}\t{}\t{a}\t{b}\t{}\t{}",d.id,d.row,safe(&d.key),safe(&d.before),safe(&d.saved));
    }
}
fn apply_some(s:&mut State,folder:&Path,request:&str)->io::Result<String>{
    let stale=||Error::other("Настройки изменились. Открой сравнение ещё раз.");
    let mut args=request.split('\t');
    let name=args.next().ok_or_else(stale)?;
    let expected=args.next().and_then(|v|v.parse::<u64>().ok()).ok_or_else(stale)?;
    let ids=args.next().ok_or_else(stale)?;
    if ids.is_empty()||args.next().is_some()||read_settings(&folder.join("selected.txt"))?.as_deref().map(str::trim)!=Some(name){return Err(stale())}
    let (stamp,changes)=differences(s,folder,name)?;
    if stamp!=expected{return Err(stale())}
    let mut selected=Vec::new();
    let mut hotkey=modern::configured_hotkey().to_string();
    let mut edits=std::collections::BTreeMap::new();
    let mut options=String::new();
    for id in ids.split(','){
        let d=changes.iter().find(|d|d.id==id).ok_or_else(stale)?;
        if selected.contains(&id){return Err(stale())}
        selected.push(id);
        if d.binding{
            edits.insert(binding_id(&d.key),d);
        }else if d.key=="menu_key"{
            hotkey=d.saved.clone();
        }else{
            let _=writeln!(options,"{}={}",d.key,d.saved);
        }
    }
    let mut text=format!("VPC1 {name}\nmenu_key={hotkey}\n{options}{SPLIT}");
    if !edits.is_empty(){
        let raw=mnk::preset_keys().ok_or_else(stale)?;
        for line in raw.lines(){
            if let Some((k,_))=binding_pair(line)
                && let Some(d)=edits.remove(&binding_id(k)){
                let _=writeln!(text,"{k} = {}",d.saved);
            }else{let _=writeln!(text,"{line}");}
        }
        for d in edits.values(){let _=writeln!(text,"{} = {}",d.key,d.saved);}
    }
    let skipped=restore(s,&text,name,folder)?;
    Ok(format!("Применено из пресета «{name}» — {}. Для части настроек может потребоваться перезапуск.",selected.len().saturating_sub(skipped)))
}

fn run(s:&mut State,folder:&Path,action:&str,name:&str) -> io::Result<String> {
    if action=="PICK"{return apply_some(s,folder,name)}
    let path=location(folder,name)?;
    std::fs::create_dir_all(folder)?;
    let prior=read_settings(&path)?;
    if action=="DELETE" {
        let text=prior.as_deref().ok_or_else(|| Error::other("Пресет не найден"))?;
        if text.lines().next()!=Some(format!("VPC1 {name}").as_str()) ||
            !std::fs::symlink_metadata(&path)?.is_file() || !text.contains(SPLIT) {
            return Err(Error::other("Файл пресета повреждён"));
        }
        let active=folder.join("selected.txt");
        let clear=read_settings(&active)?.as_deref()==Some(name);
        if clear {save(&active,Some(name),"")?;}
        if let Err(e)=std::fs::remove_file(&path) {
            if clear {let _=save(&active,Some(""),name);}
            return Err(e);
        }
        return Ok(format!("Пресет «{name}» удалён."));
    }
    let message=match action {
        "NEW"|"SAVE"=>{
            if prior.is_some() && action=="NEW" {return Err(Error::other("Это имя уже занято"))}
            if prior.is_none() && action=="SAVE" {return Err(Error::other("Пресет не найден"))}
            let saved = shared_snapshot(s,name,prior.as_deref())?;
            save(&path,prior.as_deref(),&saved)?;
            format!("Пресет «{name}» сохранён.")
        }
        "LOAD"=>{
            let count=restore(s,prior.as_deref().ok_or_else(||Error::other("Пресет не найден"))?,name,folder)?;
            if count==0 {format!("Применён «{name}». Для части настроек может потребоваться перезапуск.")}
            else {format!("Применён «{name}». Пропущено несовместимых параметров: {count}.")}
        }
        _=>return Err(Error::other("Неизвестная команда"))
    };
    let active=folder.join("selected.txt");
    save(&active,read_settings(&active)?.as_deref(),name)?;
    Ok(message)
}

// Write the preset before signalling the launcher. Its config is owned by
// the launcher alone. An existing profile can include locked or future keys.
fn shared_snapshot(s:&State,name:&str,prior:Option<&str>)->io::Result<String>{
    use std::collections::HashSet;
    let current=snapshot(s,name)?;
    let Some(prior)=prior else{return Ok(current)};
    let prior=prior.replace("\r\n","\n");
    let (original,keys)=prior.split_once(SPLIT).ok_or_else(||Error::other("Файл профиля повреждён"))?;
    if original.lines().next()!=Some(format!("VPC1 {name}").as_str()){
        return Err(Error::other("Профиль изменён в лаунчере"));
    }
    let (head,now)=current.split_once(SPLIT).ok_or_else(||Error::other("Некорректный профиль"))?;
    let fields=head.lines().filter_map(|line|line.split_once('=').map(|p|p.0)).collect::<HashSet<_>>();
    let mut result=head.to_owned();
    for line in original.lines().skip(1){
        if let Some((key,_))=line.split_once('=') && !fields.contains(key) && !key.starts_with("controller_"){
            result.push('\n');result.push_str(line);
        }
    }
    result.push_str(SPLIT);
    result.push_str(if now.is_empty(){keys}else{now});
    Ok(result)
}

pub(super) fn autosave(s:&mut State)->io::Result<()>{
    let folder=home()?;
    std::fs::create_dir_all(&folder)?;
    let selected=folder.join("selected.txt");
    let old=read_settings(&selected)?;
    let active=old.as_deref().unwrap_or("").trim();
    if active.is_empty() || active=="Default" {
        let name=(1..).map(|i|format!("Profile {i}"))
            .find(|name|location(&folder,name).is_ok_and(|p|!p.exists())).unwrap();
        run(s,&folder,"NEW",&name)?;
        return notify(&folder,"NEW",&name);
    }
    let path=location(&folder,active)?;
    let prior=read_settings(&path)?.ok_or_else(||Error::other("Активный профиль отсутствует"))?;
    let next=shared_snapshot(s,active,Some(&prior))?;
    if prior!=next {
        if read_settings(&selected)?!=old{return Err(Error::other("Активный профиль изменился"))}
        save(&path,Some(&prior),&next)?;
    }
    notify(&folder,"SAVE",active)
}

pub(super) fn command(s:&mut State,action:&str,name:&str)->io::Result<String>{
    let folder=home()?;
    let name=name.trim();
    if !linked(){return run(s,&folder,action,name)}
    if name.eq_ignore_ascii_case("Default")||!matches!(action,"NEW"|"DELETE"|"LOAD"){
        return Err(Error::other("Недоступно для общего профиля"))
    }
    let active=read_settings(&folder.join("selected.txt"))?.unwrap_or_default();
    if name.to_lowercase()==active.trim().to_lowercase()&&action=="DELETE"{
        return Err(Error::other("Сначала выбери другой профиль"))
    }
    let result=run(s,&folder,action,name)?;
    notify(&folder,action,name)?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore="Needs isolated settings and global key state"]
    fn perf_key_profile_conflict() {
        let dir = PathBuf::from(std::env::var_os("VODKA_FIXTURE").unwrap());
        assert_eq!(std::env::var_os("LOCALAPPDATA").unwrap(), dir.as_os_str());
        super::super::super::load(dir.join("settings.ini"));
        let mut guard = state();
        let s = guard.as_mut().unwrap();
        let folder = home().unwrap();
        modern::set_saved_key(123);
        let id = s.opts.iter().position(|o| o.def.key=="panel_key").unwrap();
        let f12 = s.opts[id].def.choices.iter().position(|c| c.text=="f12").unwrap();
        // The native shortcut editor rejects a new collision. Importing two
        // independently saved keys can still encounter an existing conflict.
        change(s,id,Some(f12));
        assert!(!crate::modules::gameinput::is_perf_key(123));
        assert_eq!(modern::hotkey(),123);
        let imported=snapshot(s,"Test").unwrap().replace("panel_key=default","panel_key=f12");
        restore(s,&imported,"Test",&folder).unwrap();
        assert!(crate::modules::gameinput::is_perf_key(123));
        assert_eq!(modern::hotkey(),121);
        let body = snapshot(s,"Test").unwrap();
        assert!(body.contains("menu_key=123"));
        let next = body.replace("menu_key=123","menu_key=121").replace("panel_key=f12","panel_key=f9");
        restore(s,&next,"Test",&folder).unwrap();
        assert_eq!(modern::hotkey(),121);
        assert_eq!(modern::configured_hotkey(),121);
        assert!(crate::modules::gameinput::is_perf_key(120));
        set_menu_binding(s,113).unwrap();
        assert_eq!(modern::hotkey(),113);
        let new=snapshot(s,"Test").unwrap();
        assert!(new.contains("menu_key=113\n") && new.contains("menu_key=f2\n"));
        set_menu_binding(s,45).unwrap();
        assert_eq!(modern::hotkey(),45);
        assert!(snapshot(s,"Test").unwrap().contains("menu_key=default\n"));
        restore(s,&new,"Test",&folder).unwrap();
        assert_eq!(modern::hotkey(),113);
        std::fs::write(location(&folder,"Test").unwrap(),new).unwrap();
        assert!(differences(s,&folder,"Test").unwrap().1.is_empty());
        modern::set_saved_key(123);
        let id=s.opts.iter().position(|o|o.def.key=="menu_key").unwrap();
        let f10=s.opts[id].def.choices.iter().position(|c|c.text=="f10").unwrap();
        change(s,id,Some(f10));
        assert_eq!(modern::configured_hotkey(),121);
    }
    #[test]
    #[ignore="Isolated keyboard-disabled profile"]
    fn disabled_keyboard_keeps_bindings_092(){
        let dir=PathBuf::from(std::env::var_os("VODKA_FIXTURE").unwrap());
        assert_eq!(std::env::var_os("LOCALAPPDATA").unwrap(),dir.as_os_str());
        super::super::super::load(dir.join("settings.ini"));
        let mut guard=state();
        let s=guard.as_mut().unwrap();
        assert!(!mnk::enabled());
        let folder=home().unwrap();
        let path=location(&folder,"Old").unwrap();
        let keys="GasRiseMs = 700\nX = Space\n";
        std::fs::write(&path,format!("VPC1 Old\nmenu_key=121\nframe_generation=2x{SPLIT}{keys}")).unwrap();
        run(s,&folder,"LOAD","Old").unwrap();
        run(s,&folder,"SAVE","Old").unwrap();
        let result=read_settings(&path).unwrap().unwrap();
        assert!(result.contains("frame_generation=2x"));
        assert_eq!(result.split_once(SPLIT).unwrap().1,keys);
    }
    #[test]
    #[ignore="Isolated shared profile with a pending launcher edit"]
    fn f9_reads_unseen_launcher_edit_092(){
        let dir=PathBuf::from(std::env::var_os("VODKA_FIXTURE").unwrap());
        assert_eq!(std::env::var_os("LOCALAPPDATA").unwrap(),dir.as_os_str());
        assert!(linked());
        let ini=dir.join("settings.ini");
        std::fs::write(&ini,"[picture]\nframe_generation = 2x\nperf_overlay = off\n").unwrap();
        super::super::super::load(ini.clone());
        std::fs::write(&ini,"[picture]\nframe_generation = 3x\nperf_overlay = off\n").unwrap();
        super::super::cycle_overlay();
        let folder=home().unwrap();
        let name=read_settings(&folder.join("selected.txt")).unwrap().unwrap();
        let data=read_settings(&location(&folder,&name).unwrap()).unwrap().unwrap();
        assert!(data.contains("frame_generation=3x"));
        assert!(data.contains("perf_overlay=simple"));
    }
    #[test]
    #[ignore="Uses disposable launcher/F10 profile copies"]
    fn shared_profiles_25(){
        let dir=PathBuf::from(std::env::var_os("VODKA_FIXTURE").unwrap());
        assert_eq!(std::env::var_os("LOCALAPPDATA").unwrap(),dir.as_os_str());
        assert_eq!(std::env::var_os("LARP_MNK_BINDINGS").unwrap(),dir.join("bindings.ini").as_os_str());
        assert!(linked());
        let ini=dir.join("settings.ini");
        super::super::super::load(ini.clone());
        let mut guard=state();
        let s=guard.as_mut().unwrap();
        let folder=home().unwrap();
        let base=folder.parent().unwrap();
        let right=s.opts.iter().position(|o|o.def.key=="right_stick_sensitivity").unwrap();
        let left=s.opts.iter().position(|o|o.def.key=="left_stick_sensitivity").unwrap();
        let value=|s:&State,i:usize| s.opts[i].wanted.map(|k|s.opts[i].def.choices[k].text);
        if std::env::var_os("VODKA_RETURN").is_some(){
            let back=dir.join("return/settings.ini");
            std::fs::copy(back,&ini).unwrap();
            assert!(read_live(s).unwrap());
            assert_eq!(value(s,left),Some("80%"));
            return
        }
        assert!(location(&folder,"a/b").unwrap().file_name().unwrap()=="p-~612f62.vpc");
        assert!(location(&folder,"foo\nbar").is_err());
        assert!(command(s,"NEW","Default").is_err());
        assert_eq!(location(&folder,"../a:b").unwrap().parent(),Some(folder.as_path()));
        assert!(location(&folder,&"x".repeat(41)).is_err());
        command(s,"NEW","Натив").unwrap();
        change(s,right,Some(9));
        autosave(s).unwrap();
        let original=std::fs::read_to_string(location(&folder,"Натив").unwrap()).unwrap();
        assert!(original.contains("right_stick_sensitivity=130%"));
        command(s,"NEW","Ультра").unwrap();
        change(s,right,Some(1));
        autosave(s).unwrap();
        assert_eq!(value(s,right),Some("50%"));
        assert!(command(s,"DELETE","Ультра").is_err());
        command(s,"LOAD","Натив").unwrap();
        assert_eq!(value(s,right),Some("130%"));
        assert_eq!(read_settings(&folder.join("selected.txt")).unwrap().unwrap(),"Натив");
        let text=read_settings(&ini).unwrap().unwrap();
        let mut pending=file::File::parse(&text);
        pending.set("left_stick_sensitivity","90%",s.opts[left].def.page);
        save(&ini,Some(&text),&pending.text()).unwrap();
        assert!(read_live(s).unwrap());
        assert_eq!(value(s,left),Some("90%"));
        assert_eq!(value(s,right),Some("130%"));
        assert!(!read_live(s).unwrap());
        autosave(s).unwrap();
        command(s,"NEW","Temp").unwrap();
        command(s,"LOAD","Натив").unwrap();
        command(s,"DELETE","Temp").unwrap();
        assert!(std::fs::read_dir(base).unwrap().flatten().any(|e|e.file_name().to_string_lossy().starts_with("sync-delete-")));
        autosave(s).unwrap();
        assert!(std::fs::read_to_string(base.join("sync-request.txt")).unwrap().ends_with("\tSAVE\tНатив"));
    }
    #[test]
    #[ignore="Uses disposable settings, preset and layout copies"]
    fn compare_and_select(){
        let dir=PathBuf::from(std::env::var_os("VODKA_FIXTURE").unwrap());
        assert_eq!(std::env::var_os("LOCALAPPDATA").unwrap(),dir.as_os_str());
        assert_eq!(std::env::var_os("LARP_MNK_BINDINGS").unwrap(),dir.join("bindings.ini").as_os_str());
        super::super::super::load(dir.join("settings.ini"));
        let mut guard=state();
        let s=guard.as_mut().unwrap();
        let folder=home().unwrap();
        let name="Тест 22";
        run(s,&folder,"NEW",name).unwrap();
        let saved=location(&folder,name).unwrap();
        let original=std::fs::read(&saved).unwrap();
        assert!(differences(s,&folder,name).unwrap().1.is_empty());
        let index=s.opts.iter().position(|o|o.def.key=="frame_generation").unwrap();
        let initial=s.opts[index].wanted;
        let start=experiments::preset().unwrap();
        let was=usize::from(start.contains("VODKA_BATCH_DETILE=1"));
        change(s,index,if initial==Some(2){Some(1)}else{Some(2)});
        experiments::set(Some((14,1-was))).unwrap();
        mnk::set_prompt_mode(mnk::PromptMode::Xbox).unwrap();
        let mut out=String::new();
        describe(s,&mut out);
        assert!(out.contains("DIFF\tk_prompts\tc9\t")&&out.contains("DIFF\tx14\tx14\t"));
        let (stamp,rows)=differences(s,&folder,name).unwrap();
        assert_eq!(rows.len(),3);
        let choice=|stamp:u64,ids:&str|format!("{name}\t{stamp}\t{ids}");
        for id in ["","x14,x14","unknown","g999","x14,k_invalid"]{
            assert!(run(s,&folder,"PICK",&choice(stamp,id)).is_err());
        }
        let picked=choice(stamp,&format!("g{index}"));
        run(s,&folder,"PICK",&picked).unwrap();
        assert_eq!(s.opts[index].wanted,initial);
        assert!(run(s,&folder,"PICK",&choice(stamp,"x14")).is_err());
        let (next,rows)=differences(s,&folder,name).unwrap();
        assert_eq!(rows.len(),2);
        assert_ne!(experiments::preset().unwrap(),start);
        run(s,&folder,"PICK",&choice(next,"x14,k_prompts")).unwrap();
        assert_eq!(experiments::preset().unwrap(),start);
        assert!(differences(s,&folder,name).unwrap().1.is_empty());
        assert_eq!(std::fs::read(&saved).unwrap(),original);
        assert_eq!(read_settings(&folder.join("selected.txt")).unwrap().unwrap(),name);
    }
    #[cfg(windows)]
    #[test]
    #[ignore="Uses disposable preset and binding copies"]
    fn locked_ultra_switch(){
        use std::os::windows::fs::OpenOptionsExt;
        let dir=PathBuf::from(std::env::var_os("VODKA_FIXTURE").unwrap());
        let ini=dir.join("bindings.ini");
        assert_eq!(std::env::var_os("LARP_MNK_BINDINGS").unwrap(),ini.as_os_str());
        assert_eq!(std::env::var_os("LOCALAPPDATA").unwrap(),dir.as_os_str());
        super::super::super::load(dir.join("settings.ini"));
        let mut guard=state();
        let s=guard.as_mut().unwrap();
        let folder=dir.join("legacy");
        let before=std::fs::read(&ini).unwrap();
        let scratch=ini.with_extension("ini.new");
        std::fs::copy(&ini,&scratch).unwrap();
        let lock=|path:&Path|std::fs::OpenOptions::new().read(true).share_mode(3).open(path).unwrap();
        let _stale=lock(&scratch);
        let hold=lock(&ini);
        for (name,mode) in [("Натив","native"),("Ультра","ultra quality"),("Натив","native")]{
            run(s,&folder,"LOAD",name).unwrap();
            assert_eq!(read_settings(&folder.join("selected.txt")).unwrap().unwrap(),name);
            assert!(snapshot(s,name).unwrap().lines().any(|l|l==format!("upscaler_mode={mode}")));
            assert_eq!(std::fs::read(&ini).unwrap(),before);
            assert_eq!(std::fs::read(&scratch).unwrap(),before);
        }
        let original=snapshot(s,"Натив").unwrap();
        let changed=original.replace("Prompts = auto","Prompts = xbox").replace("upscaler_mode=native","upscaler_mode=ultra quality");
        assert!(restore(s,&changed,"Натив",&folder).is_err());
        assert_eq!(snapshot(s,"Натив").unwrap(),original);
        assert_eq!(std::fs::read(&ini).unwrap(),before);
        let unblock=std::thread::spawn(move||{
            std::thread::sleep(std::time::Duration::from_millis(32));drop(hold);
        });
        restore(s,&changed,"Натив",&folder).unwrap();
        unblock.join().unwrap();
        assert!(std::fs::read_to_string(&ini).unwrap().contains("Prompts = xbox"));
        assert_eq!(std::fs::read(&scratch).unwrap(),before);
        assert!(!std::fs::read_dir(&dir).unwrap().flatten().any(|f|f.file_name().to_string_lossy().ends_with(".tmp")));
    }
    #[test]
    fn restrict_names_to_one_profile_directory(){
        for n in ["", "  ", "../x", "a\\b", "C:x", "a\tb", "1234567890123456789012345"]{
            assert!(location(Path::new("x"),n).is_err());
        }
        assert_eq!(location(Path::new("x"),"Красиво").unwrap(),location(Path::new("x"),"красиво").unwrap());
    }
    #[test]
    #[ignore="Uses an isolated settings and profile directory"]
    fn continued_profile_roundtrip() {
        let dir = PathBuf::from(std::env::var_os("VODKA_FIXTURE").unwrap());
        assert_eq!(std::env::var_os("LOCALAPPDATA").unwrap(), dir.as_os_str());
        assert_eq!(std::env::var_os("LARP_MNK_BINDINGS").unwrap(), dir.join("bindings.ini").as_os_str());
        let folder = home().unwrap();
        assert_eq!(folder, dir.join("VodkaPC-Continued/presets"));
        std::fs::create_dir_all(&folder).unwrap();
        super::super::super::load(dir.join("settings-continued.ini"));
        let mut guard = state();
        let s = guard.as_mut().unwrap();
        let requested = ["shadow_smoothing=off", "anti_lag=on", "first_person=vehicles", "frame_rate=25", "LARP_4K_UI_PLANE=1"];
        let profile = format!("VPC1 Test\nmenu_key=121\n{}{SPLIT}", requested.join("\n"));
        assert_eq!(restore(s, &profile, "Test", &folder).unwrap(), 0);
        run(s, &folder, "NEW", "Test").unwrap();
        // Profiles without the two new settings leave them alone.
        let old = format!("VPC1 Old\nmenu_key=121\nframe_rate=120\nfirst_person=on{SPLIT}");
        assert_eq!(restore(s, &old, "Old", &folder).unwrap(), 0);
        let saved = snapshot(s, "Old").unwrap();
        for field in ["shadow_smoothing=off", "anti_lag=on", "LARP_4K_UI_PLANE=1", "frame_rate=120", "first_person=on"] {
            assert!(saved.lines().any(|entry| entry == field), "{field}");
        }
        run(s, &folder, "LOAD", "Test").unwrap();
        let saved = snapshot(s, "Test").unwrap();
        for field in requested {
            assert!(saved.lines().any(|entry| entry == field), "{field}");
        }
        assert!(!saved.lines().any(|entry| entry.starts_with("controller_")));
    }
    #[test]
    #[ignore="Uses a disposable copy of existing VPC1 presets"]
    fn legacy_presets_keep_new_controls_and_experiments(){
        let dir=PathBuf::from(std::env::var_os("VODKA_FIXTURE").unwrap());
        assert_eq!(std::env::var_os("LARP_MNK_BINDINGS").unwrap(),dir.join("bindings.ini").as_os_str());
        assert_eq!(std::env::var_os("LOCALAPPDATA").unwrap(),dir.as_os_str());
        super::super::super::load(dir.join("settings.ini"));
        let mut guard=state();
        let s=guard.as_mut().unwrap();
        let folder=dir.join("legacy");
        let presets=names(&folder);
        assert!(!presets.is_empty());
        mnk::set_auto_pad_layout(false).unwrap();
        experiments::set(Some((1,1))).unwrap();
        for i in [14,15]{experiments::set(Some((i,1))).unwrap();}
        for name in &presets{
            let data=std::fs::read_to_string(folder.join(format!("p-{}.vpc",name.to_lowercase()))).unwrap();
            let texture=data.lines().find(|line|line.starts_with("LARP_TEXTURE_AT_CACHE="))
                .unwrap_or("LARP_TEXTURE_AT_CACHE=1");
            experiments::set(Some((1,1))).unwrap();
            let note=run(s,&folder,"LOAD",name).unwrap();
            println!("{note}");
            assert!(!mnk::auto_pad_layout_enabled());
            assert!(experiments::preset().unwrap().contains(texture));
            for key in ["VODKA_BATCH_DETILE=1","VODKA_SCOPED_BARRIERS=1"] {
                assert!(experiments::preset().unwrap().contains(key));
            }
        }
        let expected=experiments::preset().unwrap();
        run(s,&folder,"NEW","Version 20").unwrap();
        mnk::set_auto_pad_layout(true).unwrap();
        experiments::set(None).unwrap();
        run(s,&folder,"LOAD","Version 20").unwrap();
        for key in ["VODKA_BATCH_DETILE=1","VODKA_SCOPED_BARRIERS=1"] {
            assert!(experiments::preset().unwrap().contains(key));
        }
        assert!(!mnk::auto_pad_layout_enabled());
        assert_eq!(experiments::preset().unwrap(),expected);
    }
    #[test]
    #[ignore="Uses disposable settings and bindings in an isolated process"]
    fn preset_roundtrip(){
        let dir=PathBuf::from(std::env::var_os("VODKA_FIXTURE").unwrap());
        assert_eq!(std::env::var_os("LARP_MNK_BINDINGS").unwrap(),dir.join("bindings.ini").as_os_str());
        super::super::super::load(dir.join("settings.ini"));
        let mut guard=state();
        let s=guard.as_mut().unwrap();
        let folder=dir.join("presets");
        let mut before=mnk::preset_keys().unwrap();
        let layout=mnk::auto_pad_layout_enabled();
        if !has_layout(&before) {
            let _=writeln!(before,"\nAutoPadLayout = {}",u8::from(layout));
        }
        let i=s.opts.iter().position(|o|o.def.key=="upscaler_sharpening").unwrap();
        let initial=s.opts[i].wanted;
        run(s,&folder,"NEW","Мой тест").unwrap();
        assert!(run(s,&folder,"NEW","мой тест").is_err());
        assert_eq!(names(&folder),["Мой тест"]);
        change(s,i,if initial==Some(0){Some(1)}else{Some(0)});
        assert_ne!(s.opts[i].wanted,initial);
        mnk::set_prompt_mode(mnk::PromptMode::Xbox).unwrap();
        assert_ne!(mnk::preset_keys().unwrap(),before);
        run(s,&folder,"LOAD","Мой тест").unwrap();
        assert_eq!(mnk::auto_pad_layout_enabled(),layout);
        assert_eq!(s.opts[i].wanted,initial);
        assert_eq!(mnk::preset_keys().unwrap(),before);
        run(s,&folder,"SAVE","Мой тест").unwrap();
        assert!(run(s,&folder,"LOAD","нет").is_err());
        let bad=snapshot(s,"Мой тест").unwrap().replace(&before,"Enabled = 0\n");
        assert!(restore(s,&bad,"Мой тест",&folder).is_err());
        assert_eq!(mnk::preset_keys().unwrap(),before);
        let current=snapshot(s,"Контроль").unwrap();
        run(s,&folder,"NEW","Второй").unwrap();
        run(s,&folder,"DELETE","Мой тест").unwrap();
        assert_eq!(names(&folder),["Второй"]);
        assert_eq!(read_settings(&folder.join("selected.txt")).unwrap().unwrap(),"Второй");
        assert!(run(s,&folder,"DELETE","../test").is_err());
        assert!(run(s,&folder,"DELETE","Мой тест").is_err());
        run(s,&folder,"DELETE","Второй").unwrap();
        assert!(names(&folder).is_empty());
        assert_eq!(read_settings(&folder.join("selected.txt")).unwrap().unwrap(),"");
        assert_eq!(snapshot(s,"Контроль").unwrap(),current);
    }
}
