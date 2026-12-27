use super::*;
use larp_settings_core::profiles as vp;
use larp_ui::i18n::{language,set_language};
pub(super) fn loc(ru:&'static str,en:&'static str)->&'static str{if language()=="ru"{ru}else{en}}
pub(super) const PROFILES:u32=30000;
pub(super) const LANG_RU:u32=30001;
pub(super) const LANG_EN:u32=30002;
pub(super) const FIND:u32=30003;
pub(super) const CLOSE:u32=30004;
pub(super) const CREATE:u32=30005;
pub(super) const CONFIRM:u32=30006;
pub(super) const CANCEL_VP:u32=30007;
pub(super) const VIEW_STATUS:u32=30008;
pub(super) const WHATS_NEW:u32=30009;
pub(super) const SELECT:u32=30100;
pub(super) const DELETE:u32=30200;
#[derive(Default)]
pub(super) struct Personal {pub(super) keys:bool,pub(super) capture:Option<usize>,pub(super) open:bool,pub(super) names:Vec<String>,pub(super) new:Option<String>,pub(super) remove:Option<String>,pub(super) health:bool}
impl AppState {
 pub(super) fn vp_action(&mut self,id:u32)->Result<Action>{
    match id{
        WHATS_NEW=>self.open_journal()?,
        LANG_RU|LANG_EN=>{let tag=if id==LANG_RU{"ru"}else{"en"};if !self.smoke{std::fs::write(self.root.join("vp-language.txt"),tag)?}set_language(tag);self.hover=None;},
        30010=>{self.vp=Personal{keys:true,..Default::default()};},
        30300..=30339 if self.writable()=>{self.vp.capture=Some((id-30300)as usize);},
        FIND=>return self.input(Input::Search),
        PROFILES=>{self.vp=Personal{open:true,names:vp::names(&self.root),..Default::default()};},
        CLOSE=>self.vp=Personal::default(),
        VIEW_STATUS=>self.vp.health=!self.vp.health,
        CANCEL_VP=>{self.vp.new=None;self.vp.remove=None;}
        CREATE if self.writable()=>{ensure!(self.vp.names.len()<12,"Максимум 12 личных пресетов");self.vp.new=Some(String::new())}
        CONFIRM if self.writable()=>{
          if let Some(name)=self.vp.new.clone(){
            let name=name.trim().to_owned();ensure!(!name.is_empty(),"Введи название");
            vp::save(&self.root,&name,&self.cfg.document(),true)?;
            self.save_now("Setting saved",|cfg|{cfg.edit_document(|doc|doc.set("meta",vp::VP,name.as_str()));Ok(())})?;
          }else if let Some(name)=self.vp.remove.clone(){
            if vp::current(&self.cfg.document())==name{
              self.save_now("Setting saved",|cfg|{cfg.edit_document(|doc|{doc.remove("meta",vp::VP);});Ok(())})?;
            }
            vp::delete(&self.root,&name)?;
          }
          self.presets=preset_library::discover(&self.root);self.vp=Personal::default();
        }
        SELECT..=30199 if self.writable()=>{
            let name=self.vp.names.get((id-SELECT)as usize).context("Preset unavailable")?.clone();
            let d=vp::read(&self.root,&name)?;
            self.save_now(&format!("{name} applied"),|cfg|{cfg.edit_document(|doc|vp::apply(doc,&d));Ok(())})?;
            self.vp=Personal::default();
        }
        DELETE..=30299 if self.writable()=>self.vp.remove=self.vp.names.get((id-DELETE)as usize).cloned(),
        _=>{}
    }
    Ok(Action::None)
 }
 pub(super) fn vp_input(&mut self,input:&Input)->Result<bool>{
   if !self.vp.open&&!self.vp.health&&!self.vp.keys{return Ok(false)}
   if self.vp.keys{
     if matches!(input,Input::Key(27)|Input::Pad(8192)){self.vp=Personal::default();return Ok(true)}
     if let (Some(row),Input::Key(k))=(self.vp.capture,input)&&let Some(key)=vp::keyname(*k){
        let action=vp::KEYS[row].0;
        self.save_now("Setting saved",|cfg|{cfg.set_control_binding(action,&key);Ok(())})?;
        self.vp.capture=None;return Ok(true)
     }
     return Ok(!matches!(input,Input::Move(..)|Input::Down(..)|Input::Up(..)))
   }
   match input{
    Input::Key(27)|Input::Pad(8192)=>self.vp=Personal::default(),
    Input::Key(13)|Input::Pad(4096) if self.vp.new.is_some()||self.vp.remove.is_some()=>{self.vp_action(CONFIRM)?;}
    Input::Key(8)=>{if let Some(ref mut s)=self.vp.new{s.pop();}},
    Input::Char(c)=>{if let Some(ref mut s)=self.vp.new&&s.len()+c.len_utf8()<=72&&!c.is_control()&&!"\\/:*?\"<>|".contains(*c){s.push(*c);}},
    Input::Move(..)|Input::Down(..)|Input::Up(..)=>return Ok(false),
    _=>{}
   }
   Ok(true)
 }
}
