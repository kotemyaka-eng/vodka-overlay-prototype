use super::*;
use super::amber::loc;
use larp_ui::appearance::{Choice,Palette,FILE};
pub(super) const TABS_START:u32=31000;
pub(super) const HEX:u32=31007;
pub(super) const SV:u32=31008;
pub(super) const HUE:u32=31009;
pub(super) const RESET:u32=31010;
pub(super) const RETURN:u32=31011;
pub(super) const OPEN:u32=31012;

pub(super) struct Editor{
    pub palette:Palette,
    pub hsv:[f32;3],
    pub edit:Option<String>,
    pub drag:Option<(u32,Rect)>,
    pub pending:bool,
    pub error:bool,
    last:Instant,
}
impl Editor{
    pub(super) fn load(root:&Path)->Self{
        let choice=Choice::read(root).unwrap_or_default();
        Self{palette:Palette::new(choice),hsv:choice.hsv(),edit:None,drag:None,pending:false,error:false,last:Instant::now()}
    }
    fn choose(&mut self,c:Choice,keep_hue:bool){
        if !keep_hue{self.hsv=c.hsv()}
        if c!=self.palette.choice||self.error{
            self.palette=Palette::new(c);self.pending=true;self.error=false;
        }
    }
    pub(super) fn store(&mut self,root:&Path,force:bool){
        if !self.pending||!force&&self.last.elapsed()<Duration::from_millis(70){return}
        self.last=Instant::now();
        self.error=core::atomic(&root.join(FILE),self.palette.choice.encode().as_bytes()).is_err();
        self.pending=false;
    }
    fn point(&mut self,x:f32,y:f32){
        let Some((id,r))=self.drag else{return};
        let fraction=((x-r.x)/r.w).clamp(0.,1.);
        if id==HUE{self.hsv[0]=fraction}
        else {self.hsv[1]=fraction;self.hsv[2]=1.-((y-r.y)/r.h).clamp(0.,1.)}
        self.choose(Choice::from_hsv(self.hsv),true);
    }
}
impl AppState {
    pub(super) fn theme_action(&mut self,id:u32)->Result<Action>{
        match id{
            OPEN=>self.goto(Page::Appearance),
            RETURN=>self.goto(if self.launch.is_some(){Page::Launching}else{Page::Home}),
            RESET=>{self.theme.edit=None;self.theme.choose(Choice::default(),false);},
            TABS_START..=31005=>{self.theme.edit=None;self.theme.choose(Choice::preset((id-TABS_START)as usize),false);},
            HEX=>{self.theme.edit=Some(String::new());self.focus=HEX;},
            _=>{}
        }
        self.theme.store(&self.root,true);
        Ok(Action::None)
    }
    pub(super) fn theme_input(&mut self,input:&Input)->bool{
        if self.page!=Page::Appearance||self.vp.open||self.vp.keys||self.vp.health{return false}
        let state=&mut self.theme;
        match *input {
            Input::Down(x,y)=>{
                state.edit=None;
                if let Some(hit)=self.hits.test(x,y,self.displayed,self.mask)&&matches!(hit.node,SV|HUE){
                    state.drag=Some((hit.node,hit.rect));self.down=None;self.focus=hit.node;
                    state.point(x,y);state.store(&self.root,true);return true
                }
            }
            Input::Move(x,y) if state.drag.is_some()=>{
                state.point(x,y);state.store(&self.root,false);return true
            }
            Input::Up(x,y) if state.drag.is_some()=>{
                state.point(x,y);state.drag=None;state.store(&self.root,true);return true
            }
            Input::Char(c) if state.edit.is_some()=>{
                if c.is_ascii_hexdigit(){
                    let s=state.edit.as_mut().unwrap();
                    if s.len()==6{s.clear()}
                    s.push(c.to_ascii_uppercase());
                    if let Some(choice)=Choice::parse_hex(s){state.choose(choice,false);state.store(&self.root,true);}
                }
                return true
            }
            Input::Key(k) if state.edit.is_some()=>{
                match k{8=>{state.edit.as_mut().unwrap().pop();},27|13|9=>state.edit=None,_=>{}}
                return true
            }
            Input::Key(k@37..=40) if matches!(self.focus,SV|HUE)=>{
                let axis=if self.focus==HUE{0}else if k==37||k==39{1}else{2};
                let step=if axis==0{1./360.}else{0.01};
                let dir=if k==39||k==38{1.}else{-1.};
                state.hsv[axis]=(state.hsv[axis]+step*dir).clamp(0.,1.);
                state.choose(Choice::from_hsv(state.hsv),true);state.store(&self.root,true);return true
            }
            Input::Key(27)|Input::Pad(8192) if self.launch.is_some()=>{self.goto(Page::Launching);return true}
            _=>{}
        }
        false
    }
}
pub(super) fn title()->&'static str{loc("Оформление","Appearance")}
