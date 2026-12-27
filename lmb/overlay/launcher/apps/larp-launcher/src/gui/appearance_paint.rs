// Color controls are painted in their actual RGB space and excluded from global recoloring.
impl AppState {
    fn draw_appearance(&mut self,p:&mut Painter,x:f32,y:f32) {
        use super::appearance::{TABS_START,SV,HUE,RESET,HEX,RETURN};
        use larp_ui::appearance::{Choice,PRESETS};
        let pal=self.theme.palette;
        let l=x+280.;let w=(936.+self.extra_width)*0.5;let r=l+w+32.;let end=r+w;
        let ink=pal.ink;let panel=pal.panel;let accent=pal.text;let muted=pal.dim;
        let field=|px,py,width,height|Rect::new(px,y+py,width,height);
        let text=|p:&mut Painter,s:&str,xx,yy,z,c|vp_label(p,s,xx,y+yy,z,c,true);
        let small=|p:&mut Painter,s:&str,xx,yy,c|vp_label(p,s,xx,y+yy,14.,c,false);
        let surface=|p:&mut Painter,rect,fill,edge|{p.rect(rect,fill,12.);p.border(rect,edge,1.,12.,None);};
        let line=pal.border;
        text(p,super::appearance::title(),l,132.,28.,WHITE);
        let reset=field(end-226.,101.,226.,40.);
        surface(p,reset,panel,if self.highlighted(RESET){accent}else{line});
        p.text_center(loc("Вернуть стандартную","Restore default"),reset.x+113.,y+126.,ty(14.),WHITE);
        p.hit(RESET,Part::Button,reset);
        if self.launch.is_some(){
            let back=field(end-458.,101.,218.,40.);
            surface(p,back,panel,line);
            p.text_center(loc("Назад к запуску","Back to session"),back.x+109.,y+126.,ty(14.),accent);
            p.hit(RETURN,Part::Button,back);
        }
        let name=pal.choice.index().map(|j|loc(PRESETS[j].0,PRESETS[j].1)).unwrap_or(loc("Свой цвет","Custom"));
        text(p,loc("Готовые темы","Themes"),l,189.,18.,WHITE);
        p.text_right(name,l+w,y+189.,ty(14.),muted,false);
        text(p,loc("В игре","In game"),r,189.,18.,WHITE);
        p.text_right(loc("Предпросмотр","Preview"),end,y+189.,ty(14.),muted,false);
        let tw=(w-20.)/3.;
        for(j,(ru,en,colors))in PRESETS.iter().enumerate(){
            let col=j%3;let row=j/3;let id=TABS_START+j as u32;
            let rect=field(l+col as f32*(tw+10.),208.+row as f32*102.,tw,92.);
            let active=pal.choice.index()==Some(j);
            let tile=Rgba::hex(colors[3]);
            p.rect(rect,tile,12.);
            let tint=if active{accent}else if self.highlighted(id){muted}else{Rgba::hex(0x45464b)};
            p.border(rect,tint,if active{2.}else{1.},12.,None);
            for (ix,c) in [colors[0],colors[4],colors[1]].into_iter().enumerate(){
                let bx=rect.x+15.+ix as f32*20.;
                p.rect(Rect::new(bx-2.,rect.y+13.,28.,28.),tile,14.);
                p.rect(Rect::new(bx,rect.y+15.,24.,24.),Rgba::hex(c),12.);
                p.border(Rect::new(bx,rect.y+15.,24.,24.),WHITE.with_alpha(45),1.,12.,None);
            }
            if active{
                let bx=rect.right()-30.;let by=rect.y+26.;
                p.segment([bx,by],[bx+5.,by+5.],2.,accent);
                p.segment([bx+5.,by+5.],[bx+14.,by-5.],2.,accent);
            }
            vp_label(p,loc(ru,en),rect.x+15.,rect.y+73.,15.,WHITE,true);
            p.hit(id,Part::Button,rect);
        }
        text(p,loc("Свой цвет","Custom color"),l,453.,18.,WHITE);
        let hex=field(l+w-168.,426.,168.,40.);
        surface(p,hex,panel,if self.theme.edit.is_some(){accent}else{line});
        p.rect(Rect::new(hex.x+12.,hex.y+10.,20.,20.),pal.accent,6.);
        p.border(Rect::new(hex.x+12.,hex.y+10.,20.,20.),muted,1.,6.,None);
        text(p,"HEX",hex.x+42.,451.,12.,muted);
        let value=self.theme.edit.as_ref().map(|s|format!("#{s}|")).unwrap_or_else(||format!("#{:06X}",pal.choice.raw()));
        text(p,&value,hex.x+76.,452.,15.,WHITE);
        p.hit(HEX,Part::Button,hex);
        let [h,s,v]=self.theme.hsv;
        let hue=|val|Rgba::hex(Choice::from_hsv([val,1.,1.]).raw());
        let sv=field(l,480.,w,172.);
        let white=Rgba::hex(0xffffff);
        let black=Rgba::hex(0);
        let ac=hue(h);
        p.gradient(sv,[white,white.mix_srgb(ac,0.5),ac],90.,12.);
        p.gradient(sv,[black.with_alpha(0),black.with_alpha(128),black],180.,12.);
        p.hit(SV,Part::Button,sv);
        let handle=Rect::new(sv.x+sv.w*s-9.,sv.y+sv.h*(1.-v)-9.,18.,18.);
        p.border(handle.inset(-1.,-1.),black.with_alpha(180),2.,10.,None);
        p.border(handle,white,2.,9.,None);
        let strip=field(l,668.,w,16.);
        for k in 0..6{
           let a=k as f32;
           let sx=strip.x+strip.w*a/6.;
           let a0=hue(a/6.);let a1=hue((a+1.)/6.);
           p.gradient(Rect::new(sx,strip.y,strip.w/6.+0.5,16.),[a0,a0.mix_srgb(a1,0.5),a1],90.,0.);
        }
        let knob=Rect::new(strip.x+strip.w*h-6.,strip.y-4.,12.,24.);
        p.rect(knob,white,6.);
        p.border(knob,black.with_alpha(90),1.,6.,None);
        p.hit(HUE,Part::Button,strip.inset(0.,-5.));
        let hint=if self.theme.error{loc("Не удалось сохранить тему. Проверь доступ к папке LMB.","Could not save theme. Check access to the LMB folder.")}
          else if self.theme.edit.is_some(){loc("Введи шесть символов HEX. Например, FF922F.","Enter six HEX digits, for example FF922F.")}
          else{loc("Цвет сразу меняется в лаунчере, F9 и F10. Остальные оттенки подбираются автоматически.","Changes immediately apply to the launcher, F9 and F10. Matching shades are chosen automatically.")};
        p.border(field(l,705.,16.,16.),if self.theme.error{PINK}else{accent},1.6,8.,None);
        text(p,"i",l+6.,718.,12.,accent);
        p.wrap(hint,l+26.,y+718.,w-32.,ty(14.),muted);
        surface(p,field(r,208.,w,548.),ink,line);
        let b=r+20.;let bw=w-40.;let x0=b+20.;let x1=end-40.;
        for (dy,key,title) in [(228.,"F9",loc("Производительность","Performance")),(452.,"F10",loc("Настройки","Settings"))]{
            let tag=field(b,dy,44.,26.);
            p.rect(tag,panel,6.);p.border(tag,line,1.,6.,None);
            p.text_center(key,b+22.,tag.y+18.,ty(13.),WHITE);
            text(p,title,b+54.,dy+18.,14.,muted);
        }
        surface(p,field(b,268.,bw,170.),panel,line);
        text(p,"30",x0,313.,24.,WHITE);text(p,"FPS",x0+40.,312.,13.,WHITE);
        text(p,"MFG",x0+85.,312.,13.,WHITE);text(p,"90",x0+125.,313.,24.,accent);
        p.text_right(loc("33,3 мс","33.3 ms"),x1,y+312.,ty(14.),muted,true);
        for k in 0..3{p.rect(field(x0,332.+k as f32*22.,x1-x0,1.),line,0.);}
        let trace=[42.,40.,43.,37.,43.,45.,42.,15.,39.,42.,39.,41.,42.,40.,43.,45.,42.,38.,44.,42.,44.,41.,42.,38.,42.,43.,39.,42.,24.,40.,42.,39.];
        let dx=(x1-x0)/(trace.len()-1)as f32;
        for (j,pair)in trace.windows(2).enumerate(){let xx=x0+j as f32*dx;p.segment([xx,y+323.+pair[0]],[xx+dx,y+323.+pair[1]],2.,pal.graph);}
        for (j,t)in ["1% low   24 FPS",loc("0,1% low   19 FPS","0.1% low   19 FPS"),loc("Пик   62 мс","Peak   62 ms")].iter().enumerate(){
            text(p,t,x0+j as f32*(bw-131.)/2.,415.,13.,WHITE);
        }
        surface(p,field(b,490.,bw,246.),panel,line);
        p.rect_corners(field(b+1.,491.,bw-2.,46.),ink,[11.,11.,0.,0.]);
        for j in 0..3{let q=x0+j as f32*7.;p.segment([q,y+520.],[q+5.,y+505.],3.7,accent);}
        text(p,loc("Настройки","Settings"),x0+32.,520.,16.,WHITE);
        text(p,"×",x1-10.,520.,18.,muted);
        p.rect(field(x0,549.,156.,34.),pal.selected,8.);
        text(p,loc("DLSS и кадры","DLSS & frames"),x0+14.,571.,14.,accent);
        for (dy,t) in [(612.,loc("Генерация кадров","Frame generation")),(658.,loc("Реконструкция лучей","Ray Reconstruction")),(704.,loc("Резкость","Sharpening"))]{
           small(p,t,x0,dy,WHITE);
           if dy<700.{p.rect(field(x0,dy+17.,x1-x0,1.),line,0.);}
        }
        text(p,loc("Выкл.","Off"),x1-162.,612.,14.,muted);text(p,"2×",x1-104.,612.,14.,muted);
        p.rect(field(x1-73.,592.,39.,29.),pal.selected,14.);
        text(p,"3×",x1-62.,612.,14.,accent);text(p,"4×",x1-21.,612.,14.,muted);
        p.rect(field(x1-34.,643.,34.,20.),pal.accent,10.);
        p.rect(field(x1-17.,646.,14.,14.),pal.contrast,7.);
        p.rect(field(x1-158.,697.,124.,5.),line,2.);
        p.rect(field(x1-158.,697.,50.,5.),pal.graph,2.);
        p.rect(field(x1-114.,693.,13.,13.),WHITE,6.);
        p.text_right(loc("0,4","0.4"),x1,y+705.,ty(14.),accent,true);
    }
}
