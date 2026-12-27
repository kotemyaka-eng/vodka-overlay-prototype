// Shared by the game and launcher. Shapes use a 16-unit square and inherit the palette.
use super::{Painter, Rgba, Rect};

#[allow(dead_code)]
#[derive(Clone, Copy)]
pub(super) enum Icon {
    Home, Layers, Monitor, Gamepad, Sliders, Flask, Play, Grid, Tools, Palette,
    Gpu, Cpu, Ram, Sun, Car, Keyboard, Search, Info, Reset, Down, Left, Right,
}

pub(super) fn draw(p: &mut Painter, icon: Icon, x: f32, y: f32, size: f32, c: Rgba) {
    use Icon::*;
    let k = size / 16.;
    let pt = |a:f32,b:f32| [x+k*a,y+k*b];
    let path = |p:&mut Painter, points:&[(i8,i8)]| {
        for pair in points.windows(2) {
            let [(a,b),(d,e)] = [pair[0],pair[1]];
            p.segment(pt(a as f32,b as f32),pt(d as f32,e as f32),1.35*k,c);
        }
    };
    let outline = |p:&mut Painter,a:f32,b:f32,w:f32,h:f32,r:f32| {
        p.border(Rect::new(x+a*k,y+b*k,w*k,h*k),c,1.35*k,r*k,None);
    };
    let dot = |p:&mut Painter,a:f32,b:f32| p.rect(Rect::new(x+(a-1.)*k,y+(b-1.)*k,2.*k,2.*k),c,k);
    match icon {
        Home => path(p,&[(1,7),(8,1),(15,7),(15,15),(10,15),(10,10),(6,10),(6,15),(1,15),(1,7)]),
        Layers => {
            path(p,&[(1,5),(8,1),(15,5),(8,9),(1,5)]);
            for i in [8,11] { path(p,&[(1,i),(8,i+4),(15,i)]); }
        }
        Monitor => {outline(p,0.,1.,16.,11.,2.);path(p,&[(8,12),(8,15)]);path(p,&[(5,15),(11,15)]);}
        Gamepad => {
            path(p,&[(1,13),(2,5),(4,3),(12,3),(14,5),(15,13),(13,14),(10,11),(6,11),(3,14),(1,13)]);
            path(p,&[(4,7),(6,7)]);path(p,&[(5,6),(5,8)]);dot(p,10.,8.);dot(p,12.,6.);
        }
        Sliders => for (a,b) in [(5,3),(11,8),(6,13)] {
            path(p,&[(1,b),(15,b)]);path(p,&[(a,b-2),(a,b+2)]);
        },
        Flask => {
            path(p,&[(5,1),(11,1)]);path(p,&[(6,1),(6,6),(1,14),(2,15),(14,15),(15,14),(10,6),(10,1)]);
            path(p,&[(4,10),(12,10)]);
        }
        Play => path(p,&[(3,1),(15,8),(3,15),(3,1)]),
        Grid => for a in [1.,9.] {for b in [1.,9.] {outline(p,a,b,6.,6.,1.5);}},
        Tools => path(p,&[(1,13),(7,7),(7,4),(10,1),(12,1),(10,4),(12,6),(15,4),(15,6),(12,9),(9,9),(3,15),(1,13)]),
        Palette => {
            outline(p,0.,0.,16.,16.,8.);
            for (a,b) in [(4.,8.),(6.,4.),(10.,4.),(12.,8.)]{dot(p,a,b);}
        }
        Gpu => {
            outline(p,1.,3.,15.,9.,1.);path(p,&[(1,2),(1,14)]);path(p,&[(4,14),(8,14)]);
            for a in [4.,10.] {outline(p,a,5.,4.,5.,2.);}
        }
        Cpu => {
            outline(p,2.,2.,12.,12.,3.);outline(p,5.,5.,6.,6.,1.);
            for i in [5,8,11] {for (a,b) in [(0,2),(14,16)] {
                path(p,&[(a,i),(b,i)]);path(p,&[(i,a),(i,b)]);
            }}
        }
        Ram => {
            outline(p,0.,3.,16.,9.,2.);
            for i in [3,6,9,12] {path(p,&[(i,12),(i,14)]);path(p,&[(i,6),(i,8)]);}
        }
        Sun => {
            outline(p,4.,4.,8.,8.,4.);
            for i in 0..8 {
                let (s,t)=(i as f32*std::f32::consts::FRAC_PI_4).sin_cos();
                p.segment(pt(8.+6.*s,8.+6.*t),pt(8.+7.5*s,8.+7.5*t),1.35*k,c);
            }
        }
        Car => {
            path(p,&[(2,11),(1,11),(1,6),(4,4),(9,4),(12,7),(15,8),(15,11),(14,11)]);
            path(p,&[(6,11),(10,11)]);
            for i in [2.,10.] {outline(p,i,9.,4.,4.,2.);}
        }
        Keyboard => {
            outline(p,0.,2.,16.,12.,2.);
            for i in [4.,8.,12.] {for j in [5.,8.] {dot(p,i,j);}}path(p,&[(5,11),(11,11)]);
        }
        Search => {outline(p,0.,0.,12.,12.,6.);path(p,&[(10,10),(15,15)]);}
        Info => {outline(p,0.,0.,16.,16.,8.);path(p,&[(8,7),(8,11)]);dot(p,8.,5.);}
        Reset => {
            path(p,&[(1,2),(1,6),(5,6)]);path(p,&[(1,6),(5,2),(10,2),(14,5),(14,11),(10,14),(5,14),(2,11)]);
        }
        Down => path(p,&[(3,6),(8,11),(13,6)]),
        Left => path(p,&[(10,3),(5,8),(10,13)]),
        Right => path(p,&[(6,3),(11,8),(6,13)]),
    }
}
