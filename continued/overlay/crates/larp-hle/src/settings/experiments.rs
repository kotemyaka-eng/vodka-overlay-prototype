//! Opt-in launch settings. Use the runner's existing readers, never change the
//! Windows user environment or override a value provided by the launcher.
use std::fmt::Write as _;
use std::io;
use std::path::PathBuf;
use std::sync::OnceLock;
use super::{read_ini as read_settings,save_ini as save};

struct OptionDef {
    key:&'static str,ru:&'static str,en:&'static str,help:&'static str,desc:&'static str,
    values:&'static [&'static str],initial:usize,
}
pub(super) const COUNT:usize=17;
const DEFS:[OptionDef;COUNT]=[
    OptionDef {key:"LARP_RECORD_PRIORITY",ru:"Приоритет отрисовки",en:"Render thread priority",help:"Повышает приоритет потоков записи команд рендера в пределах ограничений игры.",desc:"Raises render recording priority within the game's limits.",values:&["0","1"],initial:0},
    OptionDef {key:"LARP_TEXTURE_AT_CACHE",ru:"Кеш поиска текстур",en:"Texture lookup cache",help:"Потоки повторно используют результаты недавнего поиска текстур.",desc:"Workers reuse recent texture lookups.",values:&["0","1"],initial:0},
    OptionDef {key:"LARP_SUN_TILE_PACK",ru:"Солнечные тени · тест",en:"Sun shadows · test",help:"Проверяет экспериментальную обработку участков солнечной тени. Если тени искажаются, выключи параметр.",desc:"Tests sun shadow tile flags. Turn off if shadows look incorrect.",values:&["0","1"],initial:1},
    OptionDef {key:"LARP_FRAME_WARP_ORBIT",ru:"Frame Warp · камера от 3-го лица",en:"Frame Warp · third-person camera",help:"Задаёт долю смещения камеры от третьего лица. 0% отключает смещение.",desc:"Scales third-person camera translation. 0% disables translation.",values:&["0","0.25","0.5","0.75","1"],initial:0},
    OptionDef {key:"LARP_FRAME_WARP_PITCH",ru:"Frame Warp · наклон камеры",en:"Frame Warp · stick pitch",help:"Меняет прогноз наклона камеры от стика. На движение мыши не влияет.",desc:"Scales predicted stick pitch without changing mouse movement.",values:&["0","0.25","0.5","0.75","1"],initial:0},
    OptionDef {key:"LARP_FRAME_WARP_EDGE_PAD",ru:"Frame Warp · запас по краям",en:"Frame Warp · edge padding",help:"Зеркально расширяет края перед обработкой. На краях могут появиться копии объектов.",desc:"Mirrors the edges before warping. Objects at the edges may appear twice.",values:&["0","32","64","96","128","192","256"],initial:3},
    OptionDef {key:"LARP_FRAME_WARP_WITH_FG",ru:"Frame Warp + генерация DLSS",en:"Frame Warp + DLSS generation",help:"Разрешает совместную работу с генерацией DLSS. Возможны артефакты. Сама генерация включается отдельно.",desc:"Allows use with DLSS frame generation. Artifacts are possible. Enable frame generation separately.",values:&["0","1"],initial:1},
    OptionDef {key:"LARP_FRAME_WARP_FG_FIELD",ru:"Frame Warp · коррекция движения",en:"Frame Warp · distortion field",help:"Требует Frame Warp и генерацию DLSS вместе. Коррекция учитывает только вращение камеры.",desc:"Requires Frame Warp with DLSS generation. Only camera rotation is corrected.",values:&["0","1"],initial:1},
    OptionDef {key:"LARP_DSTORAGE_PRIORITY",ru:"Приоритет загрузки данных",en:"Storage worker priority",help:"Уравнивает приоритет загрузки данных и обработки команд отрисовки.",desc:"Matches the priority of storage workers to command translation.",values:&["0","match"],initial:0},
    OptionDef {key:"LARP_ADAPTIVE_MIP_LIMITS",ru:"Адаптивная загрузка текстур",en:"Adaptive texture streaming",help:"Подстраивает объём работы с текстурами, когда кадры начинают запаздывать.",desc:"Adjusts texture job limits when frames fall behind.",values:&["0","1"],initial:0},
    OptionDef {key:"LARP_CUT_PSO_PRELOAD",ru:"Предзагрузка шейдеров кат-сцен",en:"Cutscene pipeline preload",help:"Готовит графические конвейеры для роликов заранее. Может увеличить время запуска.",desc:"Preloads cutscene pipelines. Startup may take longer.",values:&["0","1"],initial:0},
    OptionDef {key:"LARP_WARM_SIBLINGS",ru:"Предзагрузка связанных шейдеров",en:"Related pipeline preload",help:"Подготавливает похожие графические конвейеры до их первого использования.",desc:"Prepares related graphics pipelines before first use.",values:&["0","1"],initial:0},
    OptionDef {key:"LARP_STRIPED_SWEEP",ru:"Поэтапная очистка дескрипторов",en:"Staggered descriptor cleanup",help:"Распределяет очистку дескрипторов между несколькими проходами.",desc:"Splits descriptor cleanup across multiple passes.",values:&["0","1"],initial:0},
    OptionDef {key:"LARP_UPLOAD_TAILS",ru:"Повторное использование буферов",en:"Reuse upload buffer space",help:"Использует свободное место в конце буферов загрузки.",desc:"Reuses free space at the end of upload buffers.",values:&["0","1"],initial:0},
    OptionDef {key:"VODKA_BATCH_DETILE",ru:"Пакетная обработка текстур",en:"Batch texture processing",help:"Объединяет обработку текстур на видеокарте. При графических артефактах отключи этот параметр.",desc:"Batches texture work on the GPU. Disable if you see artifacts.",values:&["0","1"],initial:1},
    OptionDef {key:"VODKA_SCOPED_BARRIERS",ru:"Выборочная синхронизация GPU",en:"Scoped GPU barriers",help:"Ограничивает ожидание на видеокарте только нужными операциями. При нестабильности отключи этот параметр.",desc:"Limits GPU waits to the operations that need them. Disable if unstable.",values:&["0","1"],initial:0},
    OptionDef {key:"LARP_4K_UI_PLANE",ru:"Отдельный слой интерфейса в 4K",en:"Separate UI layer at 4K",help:"При 3840×2160 отделяет интерфейс от сцены для Reflex 2 Frame Warp. Требует ещё 64 МиБ видеопамяти.",desc:"Separates the HUD from the scene at 3840×2160 for Reflex 2 Frame Warp. Uses an extra 64 MiB of VRAM.",values:&["0","1"],initial:0},
];
static EXTERNAL:OnceLock<[Option<String>;COUNT]>=OnceLock::new();
fn env()->&'static [Option<String>;COUNT]{
    EXTERNAL.get_or_init(||std::array::from_fn(|i|std::env::var(DEFS[i].key).ok()))
}
fn path()->io::Result<PathBuf>{
    Ok(PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or_else(||io::Error::other("LOCALAPPDATA"))?)
        .join("VodkaPC-Continued").join("experiments.ini"))
}
fn parse(raw:&str)->[usize;COUNT]{
    let mut values=std::array::from_fn(|i|DEFS[i].initial);
    for line in raw.lines(){
        let Some((key,value))=line.split_once('=') else{continue};
        if let Some(i)=DEFS.iter().position(|x|x.key==key.trim())
            && let Some(n)=DEFS[i].values.iter().position(|&s|s==value.trim()){
            values[i]=n;
        }
    }
    values
}
fn serialize(values:&[usize;COUNT],preset:bool)->String{
    let mut text=String::new();
    for (i,d) in DEFS.iter().enumerate(){
        if preset&&env()[i].is_some(){continue}
        let _=writeln!(text,"{}={}",d.key,d.values[values[i]]);
    }
    text
}
#[cfg(windows)]
pub fn startup(){
    let locked=env();
    let Ok(Some(raw))=path().and_then(|p|read_settings(&p)) else{return};
    for (i,n) in parse(&raw).into_iter().enumerate(){
        let d=&DEFS[i];
        if locked[i].is_none() && n!=d.initial {
            // SAFETY: Windows process only, before logging and worker startup.
            // Both the name and the value are constants from DEFS.
            unsafe {std::env::set_var(d.key,d.values[n])};
        }
    }
}
pub(super) struct Edit {
    path:PathBuf, before:Option<String>, values:[usize;COUNT]
}
impl Edit{
    pub(super) fn open()->io::Result<Self>{
        let path=path()?;
        let before=read_settings(&path)?;
        let values=parse(before.as_deref().unwrap_or_default());
        Ok(Self{path,before,values})
    }
    pub(super) fn import(&mut self,key:&str,v:&str)->bool{
        let Some(i)=DEFS.iter().position(|d|d.key==key) else{return false};
        let Some(n)=DEFS[i].values.iter().position(|&s|s==v) else{return false};
        if env()[i].is_some(){return false}
        self.values[i]=n;
        true
    }
    pub(super) fn commit(&self)->io::Result<bool>{
        if self.values==parse(self.before.as_deref().unwrap_or_default()){return Ok(false)}
        std::fs::create_dir_all(self.path.parent().unwrap())?;
        save(&self.path,self.before.as_deref(),&serialize(&self.values,false))?;
        Ok(true)
    }
    pub(super) fn rollback(&self)->io::Result<()>{
        save(&self.path,Some(&serialize(&self.values,false)),self.before.as_deref().unwrap_or(""))
    }
}
pub(super) fn set(which:Option<(usize,usize)>)->io::Result<()>{
    let mut edit=Edit::open()?;
    if let Some((i,n))=which{
        if i>=DEFS.len()||n>=DEFS[i].values.len()||env()[i].is_some(){
            return Err(io::Error::other("Setting unavailable"));
        }
        edit.values[i]=n;
    }else{
        for (i,d) in DEFS.iter().enumerate(){if env()[i].is_none(){edit.values[i]=d.initial;}}
    }
    edit.commit().map(|_|())
}
pub(super) fn comparison(key:&str,before:&str,saved:&str)->Option<(usize,usize,usize)>{
    let i=DEFS.iter().position(|d|d.key==key)?;
    if env()[i].is_some(){return None}
    let pos=|v:&str|DEFS[i].values.iter().position(|&s|s==v);
    Some((i,pos(before)?,pos(saved)?))
}
pub(super) fn preset()->io::Result<String>{
    Ok(serialize(&Edit::open()?.values,true))
}
pub(super) fn rows(out:&mut String,first:bool){
    let config=Edit::open();
    for i in (14..COUNT).chain(8..14).chain(0..8){
        if (i<3 || i>=8)!=first {continue}
        let d=&DEFS[i];
        let labels=|en:bool| d.values.iter().enumerate().map(|(n,&v)|{
            let value=if d.values.len()==2{
                (if en {["Off","On"]}else{["Выкл.","Вкл."]})[n].to_string()
            }else if d.key.ends_with("PAD"){format!("{v} {}",if en{"px"}else{"пкс"})}
            else{format!("{}%",n*25)};
            format!("{n}={value}")
        }).collect::<Vec<_>>().join("|");
        let (kind,idx,ru,en,rh,eh)=if let Some(value)=&env()[i]{
            let v=value.replace(['\t','\n','\r','|']," ");
            ("fixed",0,format!("0={v}"),format!("0={v}"),"Задано при запуске.","Set at launch.")
        }else if let Ok(edit)=&config{
            (if d.values.len()==2{"switch"}else{"choice"},edit.values[i],labels(false),labels(true),
              "После перезапуска.","Restart required.")
        }else{
            ("fixed",0,"0=Ошибка чтения".into(),"0=Read error".into(),"Проверь experiments.ini.","Check experiments.ini.")
        };
        let (ru_note,en_note)=if (3..7).contains(&i){(" Нужен Frame Warp."," Requires Frame Warp.")}else{("","")};
        let _=writeln!(out,"ROW\t6\tx{i}\t{}\t{kind}\t{}\t{idx}\t{ru}\t{rh} {}{ru_note}\t{}\t{en}\t{eh} {}{en_note}",
            d.key,d.ru,d.help,d.en,d.desc);
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    #[cfg(windows)]
    #[ignore="Uses a disposable launch environment"]
    fn launch_override_precedence(){
        let dir=PathBuf::from(std::env::var_os("VODKA_FIXTURE").unwrap());
        assert_eq!(std::env::var_os("LOCALAPPDATA").unwrap(),dir.as_os_str());
        let file=path().unwrap();
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file,"LARP_TEXTURE_AT_CACHE=1\nLARP_RECORD_PRIORITY=1\nLARP_SUN_TILE_PACK=0\nLARP_4K_UI_PLANE=1\nLARP_FRAME_WARP_EDGE_PAD=64\nVODKA_BATCH_DETILE=0\nVODKA_SCOPED_BARRIERS=1\nOTHER=1\n").unwrap();
        startup();
        assert_eq!(std::env::var("LARP_SUN_TILE_PACK").unwrap(),"0");
        assert_eq!(std::env::var("LARP_4K_UI_PLANE").unwrap(),"1");
        assert_eq!(std::env::var("VODKA_BATCH_DETILE").unwrap(),"0");
        assert_eq!(std::env::var("VODKA_SCOPED_BARRIERS").unwrap(),"1");
        assert_eq!(std::env::var("LARP_RECORD_PRIORITY").unwrap(),"0");
        assert_eq!(std::env::var("LARP_TEXTURE_AT_CACHE").unwrap(),"1");
        assert_eq!(std::env::var("LARP_FRAME_WARP_EDGE_PAD").unwrap(),"64");
        assert!(set(Some((0,1))).is_err());
        assert!(set(Some((7,99))).is_err());
        set(Some((1,0))).unwrap();
        assert_eq!(std::env::var("LARP_TEXTURE_AT_CACHE").unwrap(),"1");
        assert_eq!(Edit::open().unwrap().values[1],0);
        assert!(!preset().unwrap().contains("LARP_RECORD_PRIORITY"));
        let mut out=String::new();
        rows(&mut out,true);rows(&mut out,false);
        assert_eq!(out.lines().count(),COUNT);
        assert!(out.contains("LARP_RECORD_PRIORITY\tfixed"));
    }
    #[test]
    fn only_known_launch_flags_and_enumerated_values(){
        assert_eq!(parse(""),[0,0,1,0,0,3,1,1,0,0,0,0,0,0,1,0,0]);
        assert_eq!(parse("LARP_RECORD_PRIORITY=1\nLARP_FRAME_WARP_ORBIT=0.25\nLARP_FRAME_WARP_EDGE_PAD=64\nLARP_FRAME_WARP_PITCH=99\nBAD=1"),[1,0,1,1,0,2,1,1,0,0,0,0,0,0,1,0,0]);
        assert_eq!(parse("LARP_4K_UI_PLANE=1")[16],1);
        for (i,d) in DEFS.iter().enumerate(){
            for k in 0..d.values.len(){
                let mut v=parse("");v[i]=k;
                assert_eq!(parse(&serialize(&v,false)),v);
            }
        }
    }
}
