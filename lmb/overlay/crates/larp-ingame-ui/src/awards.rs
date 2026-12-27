//! Achievements use the same frame, origin, scale, palette and hit map as the other F10 tabs.
use super::*;
use crate::achievements::{AchList,AchievementToastPosition as Corner,AchievementToastsMode as Mode,PAGE_ROWS};

fn path(p:&mut Painter,x:f32,y:f32,k:f32,color:Rgba,points:&[[f32;2]]){
    for pair in points.windows(2){
        let at=|pt:[f32;2]|[x+k*pt[0],y+k*pt[1]];
        p.segment(at(pair[0]),at(pair[1]),(k*1.7).max(1.25),color);
    }
}
pub(super) fn cup(p:&mut Painter,x:f32,y:f32,k:f32,c:Rgba){
    path(p,x,y,k,c,&[[-6.,-9.],[6.,-9.],[6.,-2.],[5.,1.],[2.,4.],[-2.,4.],[-5.,1.],[-6.,-2.],[-6.,-9.]]);
    for m in [-1.,1.]{
        path(p,x,y,k,c,&[[6.*m,-7.],[10.*m,-7.],[10.*m,-4.],[9.*m,-2.],[6.*m,0.]]);
    }
    path(p,x,y,k,c,&[[0.,4.],[0.,9.]]);
    path(p,x,y,k,c,&[[-5.,9.],[5.,9.]]);
}
fn gear(p:&mut Painter,x:f32,y:f32,c:Rgba){
    p.border(Rect::new(x-7.,y-7.,14.,14.),c,1.5,7.,None);
    p.border(Rect::new(x-3.,y-3.,6.,6.),c,1.35,3.,None);
    for j in 0..8{
        let (s,k)=(j as f32*std::f32::consts::FRAC_PI_4).sin_cos();
        p.segment([x+6.6*s,y+6.6*k],[x+9.*s,y+9.*k],2.2,c);
    }
}
fn lock(p:&mut Painter,x:f32,y:f32,c:Rgba){
    p.border(Rect::new(x-6.,y-1.,12.,9.),c,1.4,2.,None);
    path(p,x,y,0.9,c,&[[-4.,-1.],[-4.,-5.],[-2.,-7.],[2.,-7.],[4.,-5.],[4.,-1.]]);
    p.rect(Rect::new(x-0.8,y+2.,1.6,3.),c,0.8);
}
fn focus(p:&mut Painter,v:&View,node_id:u32,pos:usize,r:Rect){
    if v.prize.hover==Some(node_id)||(v.focus_visible&&v.focus==pos){
        p.rect(r,WHITE.with_alpha(4),9.);
    }
}
fn choices(p:&mut Painter,right_x:f32,cy:f32,values:&[&str],on:usize,node_id:u32){
    let mut xx=right_x;
    for (j,text) in values.iter().enumerate().rev(){
        let w=p.measure(text,ty(13.,true),false)+22.;
        xx-=w;
        if j==on{p.rect(Rect::new(xx,cy-14.,w-2.,28.),OR.with_alpha(13),14.);}
        txt(p,xx+10.,cy+4.5,text,13.,if j==on{OR}else{DIM},true);
        hit(p,node_id+j as u32,xx,cy-20.,w,40.);
    }
}
fn switch(p:&mut Painter,x:f32,cy:f32,on:bool){
    p.rect(Rect::new(x-34.,cy-10.,34.,20.),if on{OR}else{WHITE.with_alpha(54)},10.);
    p.rect(Rect::new(x-if on{17.}else{31.},cy-7.,14.,14.),if on{Rgba::hex(0x141519)}else{FG},7.);
}
fn options(p:&mut Painter,v:&View,a:&AchievementsSnapshot,l:f32,r:f32,y:f32){
    let cfg=a.settings;
    let labels=[lang("Уведомления","Notifications"),lang("Звук","Sound"),lang("Громкость","Volume"),
        lang("Положение","Position"),lang("Скрывать секреты","Hide secrets")];
    let ids=[node::ACH_CTRL_TOASTS,node::ACH_CTRL_SOUND,node::ACH_CTRL_VOLUME,node::ACH_CTRL_POSITION,node::ACH_CTRL_SECRETS];
    for (idx,name) in labels.iter().enumerate(){
        let cy=y+153.+idx as f32*56.;
        let area=Rect::new(l-8.,cy-26.,r-l+16.,52.);
        focus(p,v,ids[idx],idx,area);
        p.hit(ids[idx],Part::Button,area);
        txt(p,l,cy+5.,name,15.,FG,v.focus==idx&&v.focus_visible);
        p.rect(Rect::new(l,cy+27.,r-l,1.),LINE,0.);
        match idx{
          0=>choices(p,r,cy,&[lang("Авто","Auto"),lang("Вкл.","On"),lang("Выкл.","Off")],
             match cfg.toasts{Mode::Auto=>0,Mode::On=>1,Mode::Off=>2},node::ACH_MODE),
          1=>switch(p,r,cy,cfg.sound),
          2=>{
              let x=r-206.;let pos=cfg.volume as f32*1.5;
              p.rect(Rect::new(x,cy-2.,150.,5.),WHITE.with_alpha(35),2.);
              if pos>0.{p.rect(Rect::new(x,cy-2.,pos,5.),OR,2.);}
              p.rect(Rect::new(x+pos-7.,cy-7.,14.,14.),FG,7.);
              right(p,r,cy+5.,&format!("{}%",cfg.volume),14.,OR);
              for k in 0..=10{hit(p,node::ACH_VOLUME+k,x-7.5+15.*k as f32,cy-20.,15.,40.);}
          }
          3=>choices(p,r,cy,&[lang("Сверху","Top center"),lang("Снизу","Bottom center"),lang("Справа вверху","Top right"),lang("Справа внизу","Bottom right")],
             match cfg.position{Corner::TopCenter=>0,Corner::BottomCenter=>1,Corner::TopRight=>2,Corner::BottomRight=>3},node::ACH_POSITION),
          _=>switch(p,r,cy,cfg.hide_secrets)
        }
    }
    let test=Rect::new(l,y+427.,263.,42.);
    focus(p,v,node::ACH_CTRL_TEST_TOAST,5,test);
    p.rect(test,OR.with_alpha(11),10.);
    let bx=l+21.;let by=y+448.;
    path(p,bx,by,0.9,OR,&[[-7.,5.],[-5.,2.],[-5.,-3.],[-3.,-6.],[0.,-7.],[3.,-6.],[5.,-3.],[5.,2.],[7.,5.],[-7.,5.]]);
    p.rect(Rect::new(bx-2.,by+6.,4.,2.),OR,1.);
    txt(p,l+40.,by+5.,lang("Проверить уведомление","Test notification"),14.,OR,true);
    p.hit(node::ACH_CTRL_TEST_TOAST,Part::Button,test);
    if v.prize.error{
        txt(p,l,y+502.,lang("Не удалось выполнить действие. Проверь доступ к настройкам.","Action failed. Check access to settings."),13.,OR,false);
    }
    if !a.external_mod.as_str().is_empty(){
        let note=short(p,&format!("{} · {}",lang("Внешний мод","External mod"),a.external_mod.as_str()),r-l,13.);
        txt(p,l,y+536.,&note,13.,DIM,false);
    }
}
pub(super) fn draw(p:&mut Painter,v:&View,snap:Option<&AchievementsSnapshot>,x:f32,y:f32){
    let l=x+234.;let r=x+796.;
    let Some(a)=snap else{
        txt(p,l,y+100.,lang("Достижения недоступны","Achievements unavailable"),18.,DIM,true);
        return;
    };
    let list=AchList::new(a,v.ach_filter,v.prize.expanded);
    let controls=v.prize.options;
    txt(p,l,y+101.,if controls{lang("Уведомления о достижениях","Achievement notifications")}else{lang("Достижения","Achievements")},20.,FG,true);
    let gear_hot=v.prize.hover==Some(node::ACH_GEAR)||(v.focus_visible&&v.focus==if controls{6}else{list.count()+1});
    let cog=Rect::new(r-34.,y+78.,34.,34.);
    p.rect(cog,WHITE.with_alpha(4),10.);
    p.border(cog,if controls||gear_hot{OR}else{LINE},1.,10.,None);
    if controls{
        path(p,r-17.,y+95.,1.,OR,&[[0.,-7.],[-7.,0.],[0.,7.]]);
        path(p,r-17.,y+95.,1.,OR,&[[-7.,0.],[8.,0.]]);
    }else{gear(p,r-17.,y+95.,if gear_hot{OR}else{DIM})}
    p.hit(node::ACH_GEAR,Part::Button,cog);
    p.rect(Rect::new(x,y+612.,820.,1.),LINE,0.);
    let (keys,options_key)=match v.device{
       Device::Keyboard=>(lang("↑ ↓   Выбор       Enter   Открыть       Esc   Назад","↑ ↓   Select       Enter   Open       Esc   Back"),"M"),
       Device::Xbox=>(lang("↑ ↓   Выбор       A   Открыть       B   Назад","↑ ↓   Select       A   Open       B   Back"),"Y"),
       Device::PlayStation=>(lang("↑ ↓   Выбор       ×   Открыть       ○   Назад","↑ ↓   Select       ×   Open       ○   Back"),"△"),
    };
    txt(p,x+18.,y+639.,keys,12.,DIM,false);
    let action=if controls{lang("К достижениям","Achievements")}else{lang("Уведомления","Notifications")};
    right(p,r,y+639.,&format!("{options_key}    {action}"),13.,if gear_hot{OR}else{DIM});
    hit(p,node::ACH_GEAR,r-170.,y+615.,180.,38.);
    if controls{options(p,v,a,l,r,y);return}
    let head=Rect::new(l,y+124.,r-l,76.);
    p.rect(head,WHITE.with_alpha(3),12.);p.border(head,LINE,1.,12.,None);
    let medal=Rect::new(l+16.,y+140.,44.,44.);
    let show=!v.popup&&(v.prize.trophy||v.prize.hover==Some(node::ACH_CUP)||(v.focus_visible&&v.focus==list.count()+2));
    p.rect(medal,OR.with_alpha(if list.completion{48}else{12}),12.);
    if show{p.border(medal,OR,1.,12.,None);}
    cup(p,l+38.,y+162.,1.,OR);p.hit(node::ACH_CUP,Part::Button,medal);
    let done=format!("{} / {}",list.earned,list.total);
    let w=p.text(&done,l+74.,y+161.,ty(18.,true),FG,true);
    txt(p,l+86.+w,y+161.,lang("получено","unlocked"),14.,DIM,false);
    let max_g=if a.total_gamerscore==1000{"1 000".to_owned()}else{a.total_gamerscore.to_string()};
    right(p,r-16.,y+161.,&format!("{} / {max_g} G",a.earned_gamerscore),14.,OR);
    let track=r-l-90.;
    p.rect(Rect::new(l+74.,y+177.,track,5.),WHITE.with_alpha(16),3.);
    if list.earned>0{p.rect(Rect::new(l+74.,y+177.,track*list.earned as f32/list.total.max(1)as f32,5.),OR,3.);}
    let mut xx=l;
    for (name,count,filter,id) in [(lang("Все","All"),list.total,AchievementFilter::All,node::ACH_FILTER_ALL),
       (lang("Получено","Unlocked"),list.earned,AchievementFilter::Unlocked,node::ACH_FILTER_UNLOCKED),
       (lang("Осталось","Locked"),list.total-list.earned,AchievementFilter::Locked,node::ACH_FILTER_LOCKED)]{
        let label=format!("{name}  {count}");
        let width=p.measure(&label,ty(14.,true),false)+28.;let chosen=filter==v.ach_filter;
        let area=Rect::new(xx,y+212.,width,32.);
        if chosen||v.prize.hover==Some(id){p.rect(area,if chosen{OR.with_alpha(12)}else{WHITE.with_alpha(4)},16.);}
        if chosen&&v.focus==0&&v.focus_visible{p.border(area,OR.with_alpha(90),1.,16.,None);}
        txt(p,xx+14.,y+233.,&label,14.,if chosen{OR}else{DIM},true);
        p.hit(id,Part::Button,area);xx+=width+6.;
    }
    let mut start=y+254.;
    if list.group()>0{
        let group=Rect::new(l,start,r-l-10.,44.);
        p.rect(group,OR.with_alpha(10),10.);focus(p,v,node::ACH_GROUP,1,group);
        lock(p,l+18.,start+22.,OR);
        txt(p,l+39.,start+27.,&format!("{}   ·   {}",lang("Секретные достижения","Secret achievements"),list.secret_count),14.,OR,true);
        let sign=if v.prize.expanded{-1.}else{1.};
        path(p,r-30.,start+22.,1.,OR,&[[-5.,-2.*sign],[0.,3.*sign],[5.,-2.*sign]]);
        p.hit(node::ACH_GROUP,Part::Button,group);start+=44.;
    }
    let first=v.prize.first.min(list.len.saturating_sub(PAGE_ROWS));
    if list.count()==0{
        let empty=match v.ach_filter{AchievementFilter::Unlocked=>lang("Пока нет полученных достижений","No achievements unlocked yet"),
        AchievementFilter::Locked=>lang("Все достижения получены","All achievements unlocked"),
        _=>lang("Список достижений пуст","No achievements available")};
        p.text_center(empty,(l+r)*0.5,start+66.,ty(15.,true),DIM);
    }
    for (j,row) in list.rows.iter().take(list.len).skip(first).flatten().take(PAGE_ROWS).enumerate(){
        let k=first+j+list.group();let id=node::ACH_ROW_BASE+k as u32;
        let yy=start+60.*j as f32;let line=Rect::new(l,yy,r-l-10.,60.);
        focus(p,v,id,k+1,line);
        let masked=row.masked(a.settings.hide_secrets);
        let title=if masked{lang("Секретное достижение","Secret achievement")}else{row.title.as_str()};
        let condition=if masked{lang("Название откроется после получения.","The title will appear when unlocked.")}else{row.description.as_str()};
        let color=if row.unlocked(){OR}else{DIM};
        p.rect(Rect::new(l+10.,yy+13.,34.,34.),if row.unlocked(){OR.with_alpha(12)}else{WHITE.with_alpha(3)},10.);
        if row.unlocked(){path(p,l+27.,yy+30.,1.,color,&[[-7.,0.],[-2.,5.],[8.,-5.]])}else{lock(p,l+27.,yy+30.,color)}
        let tw=if row.unlocked()||row.percent>0{365.}else{417.};
        let title=short(p,title,tw,15.);let hint=short(p,condition,tw,13.);
        txt(p,l+56.,yy+24.,&title,15.,FG,true);
        txt(p,l+56.,yy+44.,&hint,13.,DIM,false);
        right(p,r-20.,yy+if row.unlocked()||row.percent>0{24.}else{35.},&format!("{} G",row.gamerscore),13.,color);
        if row.unlocked(){
            let stamp=short(p,row.unlocked_date.as_str(),102.,12.);
            right(p,r-20.,yy+44.,&stamp,12.,DIM);
        }else if row.percent>0&&!masked{
            right(p,r-20.,yy+44.,&format!("{}%",row.percent),12.,OR);
            p.rect(Rect::new(l+56.,yy+53.,tw*row.percent as f32/100.,2.),OR,1.);
        }
        p.rect(Rect::new(l+10.,yy+59.,r-l-24.,1.),LINE,0.);p.hit(id,Part::Button,line);
    }
    if list.len>PAGE_ROWS{
        let bar=300.*PAGE_ROWS as f32/list.len as f32;
        p.rect(Rect::new(r+7.,start,3.,300.),LINE,2.);
        p.rect(Rect::new(r+7.,start+300.*first as f32/list.len as f32,3.,bar),OR,2.);
    }
    if show{
        let tip=Rect::new(l+8.,y+193.,305.,68.);
        p.rect(tip,Rgba::hex(0x1b1c20),12.);p.border(tip,LINE,1.,12.,None);
        txt(p,tip.x+16.,tip.y+26.,lang("Король Леониды","King of Leonida"),14.,OR,true);
        let note=if list.completion{lang("Трофей получен","Trophy unlocked").to_owned()}
        else if language()=="ru"{format!("Получи все {} основных достижений.",list.total)}
        else{format!("Unlock all {} base achievements.",list.total)};
        txt(p,tip.x+16.,tip.y+49.,&note,13.,FG,false);
    }
}
