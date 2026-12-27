//! Palette contract shared by LMB's desktop and in-frame renderers.
//! All colors are sRGB. We preserve per-primitive opacity and never modify game pixels.
use crate::{theme::Rgba,primitives::{Kind,QuadInstance}};
use std::{path::Path,sync::{Once,atomic::{AtomicU32,Ordering}}};
pub const FILE:&str="vp-theme.txt";
pub const PRESETS:[(&str,&str,[u32;5]);6]=[
 ("Графит","Graphite",[0xff922f,0x0d0f11,0x121417,0x1e2023,0xfeca78]),
 ("Оригинал LMB","LMB Original",[0xff94b8,0x100e20,0x171326,0x201c33,0x67f4ed]),
 ("Лагуна","Lagoon",[0x46c8ff,0x09141c,0x0c1922,0x152b39,0x87e6f7]),
 ("Мята","Mint",[0x5adbb2,0x091815,0x0f201c,0x18332c,0xacf6cb]),
 ("Аметист","Amethyst",[0xb5a0ff,0x151025,0x191629,0x2a2340,0xe0b8ff]),
 ("Коралл","Coral",[0xff7166,0x1c1015,0x21171c,0x38232a,0xffb98d]),
];
#[derive(Debug,Clone,Copy,PartialEq,Eq,Default)]
pub struct Choice(u32);
const CUSTOM:u32=1<<24;
impl Choice{
 pub fn preset(i:usize)->Self{Self(if i<PRESETS.len(){i as u32}else{0})}
 pub fn custom(hex:u32)->Self{Self(CUSTOM|(hex&0xffffff))}
 pub fn index(self)->Option<usize>{(self.0<CUSTOM).then_some(self.0 as usize)}
 pub fn raw(self)->u32{self.index().map(|i|PRESETS[i].2[0]).unwrap_or(self.0&0xffffff)}
 pub fn parse_hex(s:&str)->Option<Self>{
    let s=s.trim();let digits=s.strip_prefix('#').unwrap_or(s);
    if digits.len()!=6||!digits.bytes().all(|c|c.is_ascii_hexdigit()){return None}
    u32::from_str_radix(digits,16).ok().map(Self::custom)
 }
 pub fn encode(self)->String{self.index().map(|i|format!("theme={i}\n")).unwrap_or_else(||format!("accent=#{:06X}\n",self.raw()))}
 pub fn parse(s:&str)->Option<Self>{
    let s=s.trim();if let Some(n)=s.strip_prefix("theme="){return n.parse::<usize>().ok().filter(|v|*v<PRESETS.len()).map(Self::preset)}
    Self::parse_hex(s.strip_prefix("accent=")?)
 }
 pub fn read(root:&Path)->Option<Self>{
    let file=root.join(FILE);if !file.metadata().ok().is_some_and(|m|m.is_file()&&m.len()<=64){return None}
    Self::parse(&std::fs::read_to_string(file).ok()?)
 }
 pub fn hsv(self)->[f32;3]{
    let c=Rgba::hex(self.raw());let [r,g,b]=[c.r,c.g,c.b].map(|v|v as f32/255.);
    let v=r.max(g).max(b);let d=v-r.min(g).min(b);
    let h=if d==0.{0.}else if v==r{((g-b)/d).rem_euclid(6.)}else if v==g{(b-r)/d+2.}else{(r-g)/d+4.};
    [h/6.,if v>0.{d/v}else{0.},v]
 }
 pub fn from_hsv([h,s,v]:[f32;3])->Self{
    let channel=|n:f32|{let k=(n+6.*h).rem_euclid(6.);(255.*v*(1.-s*k.min(4.-k).clamp(0.,1.))).round().clamp(0.,255.)as u32};
    Self::custom((channel(5.)<<16)|(channel(3.)<<8)|channel(1.))
 }
}
pub fn rgb(c:Rgba)->u32{(u32::from(c.r)<<16)|(u32::from(c.g)<<8)|u32::from(c.b)}
fn luminance(c:Rgba)->f32{
 let [r,g,b]=[c.r,c.g,c.b].map(|v|{let n=v as f32/255.;if n<=0.04045{n/12.92}else{((n+0.055)/1.055).powf(2.4)}});
 0.2126*r+0.7152*g+0.0722*b
}
#[derive(Clone,Copy,Debug)]
pub struct Palette{
 pub choice:Choice,pub ink:Rgba,pub paper:Rgba,pub panel:Rgba,pub accent:Rgba,pub text:Rgba,pub contrast:Rgba,
 pub graph:Rgba,pub tint:Rgba,pub selected:Rgba,pub border:Rgba,pub dim:Rgba,pub buttons:[Rgba;3],
}
impl Palette{
 pub fn new(choice:Choice)->Self{
    let h=Rgba::hex;let accent=h(choice.raw());
    let original=choice.index()==Some(1);
    let (ink,paper,panel)=if let Some(i)=choice.index(){
      let [_,a,b,c,_]=PRESETS[i].2;(h(a),h(b),h(c))
    }else{
      (h(0x0c0e10).mix_srgb(accent,0.04),h(0x101215).mix_srgb(accent,0.06),h(0x1b1d21).mix_srgb(accent,0.10))
    };
    let mut text=accent;
    for step in 1..=25{if (luminance(text)+0.05)/(luminance(panel)+0.05)>=5.5{break}
        text=accent.mix_srgb(h(0xfaf9f7),step as f32/25.);}
    let contrast=if luminance(accent)>0.179{h(0x07080a)}else{h(0xffffff)};
    let graph=if original{h(0x67f4ed)}else{text};
    let tint=ink.mix_srgb(text,0.16);let selected=ink.mix_srgb(text,0.20);
    let border=panel.mix_srgb(h(0xffffff),0.11);
    let dim=if original{h(0xc9c6dc)}else{h(0xb9b8b8)};
    let buttons=if original{[h(0xffc573),h(0xff9184),h(0xff75b6)]}else{[accent;3]};
    Self{choice,ink,paper,panel,accent,text,contrast,graph,tint,selected,border,dim,buttons}
 }
 // Preserve the source role rather than comparing colors after palette conversion.
 fn map(&self,c:Rgba,k:Kind)->Rgba{
    let color=match rgb(c){
        0xff922f|0xffa27a|0xff5fa2|0x67f4ed=>{
          if k==Kind::SparklineSeg{self.graph}
          else if matches!(k,Kind::Glyph|Kind::Border)||c.a<255{self.text}
          else{self.accent}
        },
        0x0d0f11|0x0c0e0f|0x07060b|0x0d0b14=>self.ink,
        0x121417|0x101215|0x121316|0x101318|0x15121f=>self.paper,
        0x1e2023|0x1b1c20|0x1d1929|0x201c33=>self.panel,
        0x342418|0x39271a|0x3e2918=>self.tint,
        0x3f2919|0x442e1c=>self.selected,
        0x363739|0x4a415f=>self.border,
        0x303134|0x323336|0x262136=>self.panel.mix_srgb(self.text,0.11),
        0xb9b8b8|0xbdb4c8=>self.dim,
        0x161618|0x141519|0x14090c=>self.contrast,
        0x46c8ff if self.choice.index()==Some(1)=>self.graph,
        _=>return c,
    };color.with_alpha(c.a)
 }
 pub fn apply(&self,items:&mut[QuadInstance]){
    if self.choice==Choice::default(){return}
    for q in items {
        let kind=q.kind();
        if kind==Kind::Gradient{
           if q.color.iter().all(|v|rgb(Rgba::unpack(*v))==0xff922f){
              for (v,c) in q.color.iter_mut().zip(self.buttons){*v=c.with_alpha(Rgba::unpack(*v).a).pack()}
           }else{for v in &mut q.color{*v=self.map(Rgba::unpack(*v),kind).pack()}}
        }else{q.color[0]=self.map(Rgba::unpack(q.color[0]),kind).pack();}
    }
 }
}
static CURRENT:AtomicU32=AtomicU32::new(0);
static START:Once=Once::new();
pub fn observe(root:std::path::PathBuf){
 START.call_once(||{
    CURRENT.store(Choice::read(&root).unwrap_or_default().0,Ordering::Relaxed);
    let _=std::thread::Builder::new().name("lmb-appearance".into()).spawn(move||{
        let mut stamp=None;
        loop{
            std::thread::sleep(std::time::Duration::from_millis(100));
            let next=std::fs::metadata(root.join(FILE)).and_then(|m|m.modified()).ok();
            if stamp==next{continue}
            if let Some(v)=Choice::read(&root){
                CURRENT.store(v.0,Ordering::Relaxed);stamp=next;
            }
        }
    });
 });
}
pub fn current()->Choice{Choice(CURRENT.load(Ordering::Relaxed))}
thread_local!{static CACHE:std::cell::Cell<Option<Palette>>=const{std::cell::Cell::new(None)};}
pub fn live_palette()->Palette{
 let c=current();
 CACHE.with(|cache|{if let Some(p)=cache.get()&&p.choice==c{return p}let p=Palette::new(c);cache.set(Some(p));p})
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn appearance_roundtrip(){
   for i in 0..6{let c=Choice::preset(i);assert_eq!(Choice::parse(&c.encode()),Some(c));}
   for h in [0x000000,0x101010,0xffffff,0x333333,0xff0055,0x007fff,0x44cc55,0x8afad5]{
    let c=Choice::custom(h);assert_eq!(Choice::from_hsv(c.hsv()),c);assert_eq!(Choice::parse(&c.encode()),Some(c));
    let p=Palette::new(c);
    assert!((luminance(p.text)+0.05)/(luminance(p.panel)+0.05)>=5.49);
   }
   for s in ["#FFF","1234FF00","-12345","Xx55FF","１２３",""]{assert!(Choice::parse_hex(s).is_none())}
   assert_ne!(Choice::custom(0xff922f),Choice::default());
 }
}
