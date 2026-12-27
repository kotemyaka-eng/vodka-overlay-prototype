//! Offline importer. All output goes to a private installer staging directory.
use larp_settings_core::{toml::{LmbDoc,LmbValue,save_atomic},presets::validated,profiles as vp,registry::{REGISTRY,RAW_BLOCK_REGISTRY}};
use larp_settings::lmb_config::LmbConfig;
use std::{path::PathBuf,fs,collections::HashMap};
use anyhow::{Result,ensure};
fn ini(s:&str)->HashMap<&str,&str>{
 s.lines().filter_map(|s|s.split('#').next()?.split_once('=')).map(|(k,v)|(k.trim(),v.trim())).collect()
}
fn controls(doc:&mut LmbDoc,s:&str){
 let map=ini(s);
 let mut cfg=LmbConfig::from_document(doc.clone());
 cfg.apply_controls_preset("vodka");
 for (k,v) in cfg.controls.bindings{doc.set("controls.bindings",&k,v.as_str());}
 for (k,v) in [("MoveUp","move_up"),("MoveLeft","move_left"),("MoveRight","move_right"),("MoveDown","move_down"),("Sprint","sprint"),("X","jump"),("Y","enter_vehicle"),("LS","crouch"),("RS","look_behind"),("A","confirm"),("LB","weapon_wheel"),("RB","cover"),("Handbrake","handbrake"),("Focus","focus"),("RightStickMouse","right_stick_mouse"),("Headlights","headlights"),("AircraftYawLeft","flight_yaw_left"),("AircraftYawRight","flight_yaw_right"),("DpadUp","dpad_up"),("DpadLeft","dpad_left"),("DpadDown","dpad_down")]{
 if let Some(keys)=map.get(k).filter(|s|s.len()<64&&s.is_ascii()){doc.set("controls.bindings",v,keys.to_uppercase().as_str())}
 }
 for (k,one,two) in [("B","reload","cancel"),("Menu","menu","pause"),("View","map","view"),("DpadRight","interact","dpad_right")]{
 if let Some(keys)=map.get(k){let mut parts=keys.split(',').map(str::trim).filter(|x|!x.is_empty()&&x.len()<24&&x.is_ascii());if let Some(v)=parts.next(){doc.set("controls.bindings",one,v.to_uppercase().as_str())}if let Some(v)=parts.next(){doc.set("controls.bindings",two,v.to_uppercase().as_str())}}
 }
 doc.set("controls","preset","vodka");doc.set("controls","bindings_rev",LmbValue::Int(2));doc.set("controls","prompts","auto");
 for (k,v,b) in [("NativeAim","native_aim",true),("InvertY","invert_y",false),("MenuMouse","menu_mouse",true),("KeyboardDriving","keyboard_driving",true),("Enabled","kbm_enabled",true)]{doc.set("controls",v,LmbValue::Bool(map.get(k).map_or(b,|v|matches!(*v,"1"|"on"|"true"))));}
}
fn convert(doc:&mut LmbDoc,s:&str,launch:&serde_json::Value)->Vec<String>{
 let params=ini(s);let mut missing=Vec::new();
 for (&key,&val) in &params{
 if val=="default"||key.starts_with("LARP_")||key=="menu_key"||key.chars().any(|c|c.is_uppercase()){continue}
 let new=match key{
 "display_mode"=>"window_mode","upscaler_sharpening"=>"sharpening","upscaler_sharpener"=>"sharpen_mode",
 "neural_rendering"=>"dlss_nr","neural_rendering_strength"=>"dlss_nr_intensity","neural_rendering_detail"=>"dlss_nr_structure",
 "neural_rendering_local_tone"=>"dlss_nr_tone","neural_rendering_skin_detail"=>"dlss_nr_skin","frame_generation"=>"fg_multiplier",
 "frame_generator"=>"fg_backend","reflex"=>"latency_mode","heat_haze"=>"heatwave","anisotropic_filtering"=>"aniso_16",
 "raw_reflections"=>"rr_raw","hdr_peak_brightness"=>"hdr_peak_nits","tree_tessellation_enabled"=>"tree_tessellation",
 "frame_warp"|"perf_overlay"|"panel_scale"=>continue,_=>key};
 let section=REGISTRY.iter().find(|def|def.key==new&&matches!(def.section,"graphics"|"display"|"controls")).map(|d|d.section)
 .or_else(||RAW_BLOCK_REGISTRY.iter().any(|v|v.key==new).then_some("raw_block"));
 let v=match (key,val){
 ("upscaler_mode","ultra quality")=>"ultra-quality",("upscaler_mode","performance")=>"perf",("upscaler_mode","ultra performance")=>"ultra-perf",
 ("frame_generator","dlss")=>"dlss_streamline",("reflex",_) if params.get("frame_warp")==Some(&"on")=>"frame_warp",
 ("reflex","boost")=>"reflex_boost",("reflex","on")=>"reflex",("motion_blur","0%")=>"off",
 (_,s)=>s.trim_end_matches('%')};
 if let Some(sec)=section&&let Some(ok)=validated(sec,new,&LmbValue::from(v)){doc.set(sec,new,ok);}
 else{missing.push(format!("{key}={val}"))}
 }
 for (orig,section,key) in [("resolution","display","resolution"),("console","meta","console"),("vsync","display","vsync"),("rainFix","graphics","rain_fix"),("weatherFix","graphics","weather_fix"),("dsHaptics","controls","ds_haptics"),("dsTriggers","controls","ds_triggers"),("dlssPreset","graphics","dlss_preset")]{
 if let Some(x)=launch.get(orig){let s=x.as_str().map(|s|s.replace('_',"-")).unwrap_or_else(||x.to_string());if let Some(val)=validated(section,key,&LmbValue::from(s.as_str())){doc.set(section,key,val);}}
 }
 if let Some(&v)=params.get("LARP_FRAME_WARP_WITH_FG"){doc.set("graphics","frame_warp_with_fg",LmbValue::Bool(v=="1"));}
 if doc.get("graphics","dlss_nr").and_then(|v|v.as_bool())==Some(true){doc.set("graphics","dlss_nr_build","auto");}
 missing.sort();missing
}
fn main()->Result<()>{
 let args=std::env::args_os().skip(1).map(PathBuf::from).collect::<Vec<_>>();ensure!(args.len()==4,"Four paths required");
 let (root,src,config,out)=(&args[0],&args[1],&args[2],&args[3]);
 ensure!(!out.exists(),"Staging exists");fs::create_dir(out)?;
 let disk=if root.join("lmb.toml").exists(){fs::read_to_string(root.join("lmb.toml"))?}else{String::new()};
 let (mut current,errs)=LmbDoc::parse_with_issues(&disk);ensure!(errs.is_empty(),"Ошибка чтения lmb.toml");
 let cfg:serde_json::Value=if config.is_file(){serde_json::from_slice(&fs::read(config)?)?}else{serde_json::Value::Null};
 let common=fs::read_to_string(src.join("bindings.ini")).unwrap_or_default();
 let mut report=String::new();let mut active=None;
 if src.join("presets").is_dir(){
 for f in fs::read_dir(src.join("presets"))?{
 let p=f?.path();if p.extension().and_then(|e|e.to_str())!=Some("vpc")||p.is_symlink()||p.metadata()?.len()>1024*1024{continue}
 let raw=fs::read_to_string(&p)?;let Some(n)=raw.trim_start_matches('\u{feff}').lines().next().and_then(|v|v.strip_prefix("VPC1 "))else{continue};
 ensure!(n.len()<=72&&!n.contains(['/','\\',':']),"Неверное имя профиля");
 if root.join("presets").join(format!("vp-{n}.toml")).exists(){continue}
 let launch=if cfg["activeProfile"].as_str()==Some(n){&cfg["launch"]}else{&cfg["profiles"][n]["launch"]};
 let mut d=current.clone();let missing=convert(&mut d,&raw,launch);
 controls(&mut d,if raw.contains("MoveUp ="){&raw}else{&common});
 vp::save(out,n,&d,true)?;
 let test=vp::read(out,n)?;
 ensure!(larp_settings_core::presets::import_preset(&test.to_toml()).is_ok(),"Некорректный пресет {n}");
 report.push_str(&format!("{n} — без прямого аналога или вне допустимого диапазона LMB: {}\n",missing.join(", ")));
 if n=="Ультра_DLSS_5" {active=Some(test)}
 }}
 if let Some(preset)=active{vp::apply(&mut current,&preset);}
 else if vp::current(&current).is_empty(){controls(&mut current,&common)}
 save_atomic(out.join("lmb.toml"),&current)?;
 fs::write(out.join("vp-import.txt"),report)?;
 Ok(())
}
