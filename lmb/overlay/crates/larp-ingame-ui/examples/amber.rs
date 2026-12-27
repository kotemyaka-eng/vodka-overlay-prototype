use larp_ingame_ui::{input::{InputEvent, InputKind, Key}, settings::{Settings, SettingId, value}, shell::OverlayShell, showcase::*};
use larp_ui::{backdrop::dusk, primitives::{FramePacket, OutputSpec}, raster::{render, Image}, shade::UiParams, soft::write_png, text::{ATLAS_SIZE,TextSystem}};
const W:u32=2560;
const H:u32=1440;
struct Demo { shell:OverlayShell, host:RecordingHost, t:f64 }
impl Demo {
    fn new(style:u16)->Self {
        let boot=Settings::defaults().with(SettingId::PerfOverlayStyle,style).with(SettingId::PerfHud,value::HUD_OFF).with(SettingId::BootHint,value::OFF);
        let mut display=display_4k();
        display.width=W;
        display.height=H;
        let mut shell=OverlayShell::new(boot,display,0.);
        shell.set_perf_status(perf_status());
        let mut host=RecordingHost::default();
        for (i,s) in gameplay_samples().iter().enumerate(){
            shell.push_frame_sample(*s);
            shell.tick((i+1) as f64/60.,&mut host);
        }
        Self{shell,host,t:10.}
    }
    fn key(&mut self,key:Key) {
        for down in [true,false]{
            self.shell.handle(InputEvent{t:self.t,kind:InputKind::Key{key,down}},&mut self.host);
            for _ in 0..if down {6} else {108} {self.t+=1./120.;self.shell.tick(self.t,&mut self.host);}
        }
    }
    fn click(&mut self,code:u32){
        let mut packet=FramePacket::with_capacity();let mut text=TextSystem::new();
        let mask=self.shell.build(&mut packet,&mut text,OutputSpec::new(W,H,1),(self.t*100.)as u64).unwrap();
        self.shell.presented(packet.stamp(),mask);
        let hit=packet.hits().iter().find(|h|h.node==code).unwrap_or_else(||panic!("missing button {code}"));
        let r=hit.rect;
        for down in [true,false]{self.shell.handle(InputEvent{t:self.t,kind:InputKind::PointerButton{x:r.x+r.w/2.,y:r.y+r.h/2.,down,displayed:packet.stamp()}},&mut self.host);self.t+=0.1;self.shell.tick(self.t,&mut self.host);}
    }
    fn draw(&mut self,name:&str,bg:&Image) {
        let dir=std::path::PathBuf::from(std::env::args_os().nth(1).unwrap());
        let mut packet=FramePacket::with_capacity();
        let mut text=TextSystem::new();
        let drawn=self.shell.build(&mut packet,&mut text,OutputSpec::new(W,H,1),(self.t*100.) as u64).unwrap();
        self.shell.presented(packet.stamp(),drawn);
        let img=render(&packet,bg,text.atlas().pixels(),ATLAS_SIZE,UiParams::default());
        assert!(!packet.hits().iter().collect::<Vec<_>>().is_empty()||name.starts_with("F9"));
        let mut r=[W,H,0u32,0u32];
        for (i,(a,b)) in img.rgba.chunks_exact(4).zip(bg.rgba.chunks_exact(4)).enumerate(){
            if (0..3).any(|k|a[k].abs_diff(b[k])>9) {
                let (x,y)=(i as u32%W,i as u32/W);
                r=[r[0].min(x),r[1].min(y),r[2].max(x+1),r[3].max(y+1)];
            }
        }
        println!("{name} pixels {r:?}, glass {:?}",packet.glass().iter().take(3).map(|g|g.rect).collect::<Vec<_>>());
        if name.starts_with("F10-Theme-"){assert!(r[0]<20&&r[2]>2500);}else if name.starts_with("F10"){assert_eq!(r,[12,12,832,668]);}
        if name.ends_with("Compact"){assert_eq!(r[1],2);}
        if name.ends_with("Bottom"){assert_eq!(r[3],H-2);}
        if name.ends_with("Expanded"){assert!(r[0]>2100&&r[3]>300);}
        write_png(&img,&dir.join(format!("actual-{name}-1440p.png"))).unwrap();
        let [a,b,c,d]=r;
        let (x,y,x2,y2)=(a.saturating_sub(18),b.saturating_sub(18),(c+18).min(W),(d+18).min(H));
        let mut buf=Vec::new();
        for n in y..y2{buf.extend_from_slice(&img.rgba[((n*W+x)*4) as usize..((n*W+x2)*4) as usize]);}
        let detail=Image::from_rgba(x2-x,y2-y,buf).unwrap();
        write_png(&detail,&dir.join(format!("actual-{name}.png"))).unwrap();
    }
}
fn main(){
    let bg=dusk(W,H);if std::env::var_os("VP_NEURAL").is_some(){render_neural(&bg);return}if std::env::var_os("VP_AWARDS").is_some(){render_awards(&bg);return}
    if let Some(dir)=std::env::var_os("VP_THEME_TEST"){
        use larp_ui::appearance::{Choice,FILE,observe,current};
        let root=std::path::PathBuf::from(dir);
        std::fs::create_dir(&root).expect("fresh test folder");
        observe(root.clone());
        let mut sample=Demo::new(0);
        sample.key(Key::F9);sample.key(Key::F9);sample.key(Key::F9);sample.key(Key::F10);
        let mut packet=FramePacket::with_capacity();let mut text=TextSystem::new();
        for (j,pick) in [Choice::default(),Choice::preset(1),Choice::preset(2),Choice::preset(3),Choice::preset(4),Choice::preset(5),Choice::custom(0x24ee83),Choice::custom(0),Choice::custom(0xffffff),Choice::default()].into_iter().enumerate(){
            std::fs::write(root.join(FILE),pick.encode()).unwrap();
            let start=std::time::Instant::now();
            while current()!=pick && start.elapsed().as_millis()<1600{std::thread::sleep(std::time::Duration::from_millis(5))}
            assert_eq!(current(),pick);
            let mask=sample.shell.build(&mut packet,&mut text,OutputSpec::new(W,H,1),2500+j as u64).unwrap();
            sample.shell.presented(packet.stamp(),mask);
            let goal=larp_ui::appearance::Palette::new(pick);
            for slot in [larp_ui::primitives::SLOT_MIDDLE,larp_ui::primitives::SLOT_CORNER]{
                assert!(mask&slot!=0);
                let r=packet.ranges()[larp_ui::primitives::slot_index(slot).unwrap()];
                assert!(packet.quads()[r.start as usize..(r.start+r.len)as usize].iter().any(|q|q.color[0]==goal.text.pack()),"missing accent slot {slot} theme {j}");
            }
            if [1,3,7].contains(&j){sample.draw(&format!("F10-Theme-{j}"),&bg);}
            println!("LIVE {} {} ms",pick.encode().trim(),start.elapsed().as_millis());
        }
        println!("PASS hot palette on open F10 + F9");
        return
    }
    for (mode,style) in [("Modern",value::PERF_STYLE_MODERN)]{
        let mut a=Demo::new(style);
        for size in ["Compact","Bottom","Expanded"]{
            a.key(Key::F9);
            a.draw(&format!("F9-{mode}-{size}"),&bg);
        }
    }
    let mut test=Demo::new(0);
    for expected in [1,1,2,0]{test.key(Key::F9);assert_eq!(test.shell.settings().get(SettingId::PerfHud),expected);}
    test.key(Key::F10);test.key(Key::Other(0xbf));
    for v in b"DLSS"{test.key(Key::Other(*v));}
    let count=test.shell.rows().len();assert!(count>1);test.key(Key::F10);test.key(Key::F10);assert_eq!(test.shell.rows().len(),count);
    test.key(Key::Escape);assert_ne!(test.shell.rows().len(),count);
    assert!(larp_ingame_ui::settings::Rows::search("реконструкция",false).len()>0);
    test.click(6202);
    assert_eq!(test.shell.view().page,2);
    test.click(10001);
    assert_eq!(test.shell.settings().get(SettingId::Upscaler),1);
    test.click(6205);test.click(6500);assert!(test.shell.view().keys);
    test.click(6502);assert_eq!(test.shell.view().key_page,1);test.click(6500);
    test.click(6101);assert!(test.shell.view().popup);test.click(6110);assert_eq!(test.shell.view().naming,1);
    test.key(Key::Other(0x54));assert_eq!(test.shell.view().draft.as_str(),"t");test.key(Key::Escape);
    println!("PASS F9, F10 search + reopen, RU lookup, mouse selection, key editor and preset dialog");
    let mut b=Demo::new(value::PERF_STYLE_MODERN);
    b.key(Key::F10);
    b.draw("F10-Quick",&bg);
    b.key(Key::Tab);
    b.draw("F10-Advanced",&bg);
    for tab in ["Display","Controls","Overlay","Labs"]{
        b.key(Key::Tab);
        b.draw(&format!("F10-{tab}"),&bg);
    }
}

fn render_awards(bg:&Image) {
    use larp_ingame_ui::{achievements::{AchList,AchievementsSnapshot,AchievementFilter,AchievementRowView,AchievementTier},line::Line,shell::node};
    let mut snap=AchievementsSnapshot::default();
    snap.settings.enabled=true;
    snap.total_base=54;
    snap.total_gamerscore=1000;
    for line in include_str!("../../larp-hle/src/achievements/catalog.rs").lines().filter(|l|l.starts_with("    entry(")){
        let Some((id,_))=line[10..].split_once(',') else{continue};
        let num=if id=="PLATINUM_ID"{1000}else if let Ok(n)=id.parse::<u32>(){n}else{continue};
        let quoted:Vec<_>=line.split('"').collect();
        let fields:Vec<_>=quoted[4].trim_start_matches(", ").split(", ").collect();
        snap.rows[snap.len]=AchievementRowView{
            id:num,title:Line::format(format_args!("{}",quoted[1])),description:Line::format(format_args!("{}",quoted[3])),
            gamerscore:fields[0].parse().unwrap(),hidden:line.ends_with("true),"),
            max_value:fields[2].replace('_',"").parse().unwrap_or(54),
            tier:if num==1000{AchievementTier::Mythic}else{AchievementTier::Bronze},..Default::default()
        };
        snap.len+=1;
    }
    assert_eq!(snap.len,55);
    let list=AchList::new(&snap,AchievementFilter::All,false);
    assert_eq!((list.total,list.len,list.secret_count),(54,40,14));
    let mut demo=Demo::new(0);
    demo.host.achievements=Some(snap);
    demo.shell.open_achievements_tab(demo.t,&demo.host);
    demo.t+=0.7;demo.shell.tick(demo.t,&mut demo.host);
    assert_eq!(demo.shell.view().page,7);
    demo.draw("F10-Achievements",bg);
    demo.click(node::ACH_CUP);demo.draw("F10-Ach-Cup",bg);demo.click(node::ACH_CUP);
    demo.click(node::ACH_GROUP);assert!(demo.shell.view().prize.expanded);
    demo.draw("F10-Ach-Secrets",bg);
    demo.shell.handle(InputEvent{t:demo.t,kind:InputKind::Wheel{notches:-100}},&mut demo.host);
    assert_eq!(demo.shell.view().prize.first,49);
    demo.draw("F10-Ach-End",bg);
    demo.click(node::ACH_FILTER_UNLOCKED);
    assert_eq!(demo.shell.achievement_filter(),AchievementFilter::Unlocked);
    demo.draw("F10-Ach-Empty",bg);
    demo.click(node::ACH_FILTER_ALL);demo.click(node::ACH_GEAR);
    assert!(demo.shell.view().prize.options);
    demo.draw("F10-Ach-Options",bg);
    demo.click(node::ACH_CTRL_SOUND);
    demo.click(node::ACH_VOLUME+7);
    demo.click(node::ACH_POSITION+2);
    demo.click(node::ACH_MODE+1);
    demo.click(node::ACH_CTRL_SECRETS);
    let prefs=demo.host.achievements.as_ref().unwrap().settings;
    assert!(!prefs.hide_secrets&&!prefs.sound);
    assert_eq!(prefs.volume,70);
    assert_eq!(prefs.position.as_toml_str(),"top_right");
    demo.key(Key::Escape);assert!(!demo.shell.view().prize.options);
    demo.key(Key::M);demo.click(node::ACH_CTRL_TEST_TOAST);
    assert_eq!(demo.host.ach_test_toasts,1);
    assert_eq!(demo.host.achievements.as_ref().unwrap().unlocked_base,0);
    demo.key(Key::Escape);demo.key(Key::Tab);assert_eq!(demo.shell.view().page,8);
    let mut b=Demo::new(0);
    for j in [0,1,14,18,19,20,21,22]{
        snap.rows[j].percent=100;snap.rows[j].unlocked_date=Line::format(format_args!("25.12.2026"));
        snap.unlocked_base+=1;snap.earned_gamerscore+=snap.rows[j].gamerscore as u32;
    }
    snap.rows[12].percent=32;snap.rows[13].percent=64;
    b.host.achievements=Some(snap);
    b.key(Key::F10);b.click(6207);
    assert_eq!(b.shell.view().page,7);
    b.draw("F10-Ach-Progress",bg);
    b.click(node::ACH_FILTER_LOCKED);
    b.draw("F10-Ach-Locked",bg);
    larp_ui::i18n::set_language("en");
    b.draw("F10-Ach-English",bg);
    b.click(node::ACH_GEAR);b.draw("F10-Ach-Options-EN",bg);
    for (width,height) in [(1024,640),(1280,720),(1366,768),(1920,1080),(2560,1440),(3840,2160)]{
        let mut packet=FramePacket::with_capacity();let mut text=TextSystem::new();
        for j in 0..2{
            b.key(Key::M);let mask=b.shell.build(&mut packet,&mut text,OutputSpec::new(width,height,1),7000+j).unwrap();
            assert!(mask!=0);
            let cog=packet.hits().iter().find(|h|h.node==node::ACH_GEAR).unwrap().rect;
            assert!(cog.x>=0.&&cog.y>=0.&&cog.right()<=width as f32&&cog.bottom()<=height as f32);
        }
    }
    println!("PASS 54 + trophy, group, filters, wheel, direct entry, preview, pointer, six sizes and EN/RU");
}

fn render_neural(bg:&Image){
    use larp_ingame_ui::{telemetry::NrActivity as N,shell::node,settings::When};
    let mut demo=Demo::new(value::PERF_STYLE_MODERN);
    let boot=Settings::defaults().with(SettingId::PerfHud,0).with(SettingId::BootHint,0)
        .with(SettingId::Upscaler,value::UPSCALER_DLSS).with(SettingId::UpscaleQuality,3)
        .with(SettingId::RayReconstruction,1).with(SettingId::FrameGen,2).with(SettingId::DlssNr,1);
    let mut disp=display_4k();disp.width=W;disp.height=H;
    demo.shell=OverlayShell::new(boot,disp,0.);
    demo.shell.set_perf_status(perf_status());demo.host.caps=Some(rtx_50_caps());
    demo.key(Key::F10);demo.key(Key::Tab);
    for _ in 0..5{demo.key(Key::Down)}
    assert_eq!(demo.shell.focused(),Some(SettingId::DlssNr));
    for (state,key)in [(N::Waiting,"waiting"),(N::ActiveFp8,"active"),(N::Missing,"missing"),(N::Driver,"driver"),(N::Unavailable,"unavailable"),(N::NeedsDlss,"scale")]{
        demo.shell.set_nr_activity(state);
        demo.draw(&format!("F10-NR-{key}"),bg);
    }
    demo.shell.set_nr_activity(N::ActiveFp8);
    let idx=node::ROW_BASE+SettingId::DlssNr.index()as u32;
    demo.key(Key::Enter);
    assert_eq!(demo.host.applied.last(),Some(&(SettingId::DlssNr,0,When::Start)));
    assert_eq!(demo.host.persisted.last(),Some(&(SettingId::DlssNr,0)));
    assert!(demo.shell.view().pending.contains(SettingId::DlssNr));
    assert_eq!(demo.shell.view().nr_activity,N::ActiveFp8);
    demo.t+=4.;demo.shell.tick(demo.t,&mut demo.host); // Let the save toast finish before checking panel bounds.
    demo.draw("F10-NR-pending",bg);
    demo.click(idx);
    assert_eq!(demo.host.persisted.last(),Some(&(SettingId::DlssNr,1)));
    assert!(!demo.shell.view().pending.contains(SettingId::DlssNr));
    larp_ui::i18n::set_language("en");
    demo.shell.set_nr_activity(N::ActiveFp16);
    demo.t+=4.;demo.shell.tick(demo.t,&mut demo.host);
    demo.draw("F10-NR-en",bg);
    demo.key(Key::F10);demo.key(Key::F10);assert!(demo.shell.settings().is_on(SettingId::DlssNr));
    println!("PASS toggle, mouse, restart, active session vs request, reopen, RU and EN");
}
