using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows;
using System.Windows.Media;

internal sealed partial class SettingsPanel {
    const int Results=9;
    int returnPage;
    bool searchFocus,selectQuery;
    internal string query="";
    bool Searching {get{return page==Results;}}
    static readonly Rect searchBox=new Rect(472,12,200,40);
    static bool SearchAt(Point p){return searchBox.Contains(p);}

    void FocusSearch(bool replace){
        if(dialog!=0||busy||serviceConfirm||waiting!=""||drag||moving)return;
        groupPick=deviceFocus=-1;confirm=false;notice="";gamepad=false;
        if(!searchFocus)Send("NAMING 1");
        searchFocus=true;selectQuery=replace&&query.Length>0;
        InvalidateVisual();
    }
    void BlurSearch(){
        if(!searchFocus)return;
        searchFocus=selectQuery=false;Send("NAMING 0");InvalidateVisual();
    }
    void EndSearch(){
        BlurSearch();query="";
        if(Searching){page=returnPage;pages[Results].Clear();AdjustScroll();}
        HoverChoice(null,-1);notice="";InvalidateVisual();
    }
    void TypeQuery(int vk,bool shift){
        if(vk==8){
            SetQuery(selectQuery||query.Length==0?"":query.Substring(0,query.Length-1));
            return;
        }
        var typed=TranslateKey(vk,shift);
        if(typed.Length==0||typed.Any(Char.IsControl))return;
        SetQuery((selectQuery?"":query)+typed);
    }
    internal void SetQuery(string s){
        selectQuery=false;
        query=s.Substring(0,Math.Min(64,s.Length)).TrimStart();
        if(query.Length==0){
            if(Searching){page=returnPage;pages[Results].Clear();AdjustScroll();}
        }else{
            if(!Searching){returnPage=page;page=Results;}
            RefreshSearch(true);
        }
        HoverChoice(null,-1);notice="";confirm=false;InvalidateVisual();
    }
    static string Norm(string text){return (text??"").Trim().ToLowerInvariant().Replace('ё','е');}
    static readonly Dictionary<string,string> keyNames=new Dictionary<string,string>{
        {"пробел","space"},{"шифт","shift"},{"контрол","ctrl"},{"контрл","ctrl"},{"ввод","enter"},
        {"энтер","enter"},{"таб","tab"},{"лкм","mouse1"},{"пкм","mouse2"},{"скм","mouse3"},
        {"эскейп","esc"},{"эск","esc"},{"альт","alt"},{"делит","delete"},{"бэкспейс","backspace"}
    };
    static string Aliases(Setting r){
        if(r.Key.StartsWith("neural_rendering_"))return "dlss 5 дилсс длсс нейрорендеринг neural rendering";
        switch(r.Key){
            case "perf_overlay":return "панель fps фпс счетчик оверлей overlay simple full f9";
            case "raw_reflections":return "отражения без фильтра вода стекло dlss rr raw reflections реконструкция лучей";
            case "first_person_key":return "f7 вид от первого лица клавиша first person key";
            case "panel_key":return "f9 фпс счетчик fps хоткей panel key";
            case "frame_pacing":return "плавность фризы время кадра pacing";
            case "full_reflections":return "отражения стекло вода reflections";
            case "anisotropic_filtering":return "фильтрация 16x aniso af";
            case "color_filter":return "цветовой фильтр цвет желтый colour filter";
            case "control52":case "control53":return "самолет полет авиация aircraft numpad";
            case "pc_memory":return "видеопамять vram video memory";
            case "frame_generation":case "frame_generator":return "mfg fg фпс генерация кадров";
            case "upscaler":return "апскейл dlss длсс дилсс";
            case "upscaler_mode":return "dlss dlaa натив режим качества quality mode";
            case "neural_rendering":return "длсс дилсс";
            case "frame_rate":return "фпс лимит fps cap 25 fps 120 fps 120 фпс";
            case "upscaler_sharpener":return "фильтр резкости nis нвидиа нис nvidia image scaling sharpener";
            case "perf_alerts":return "фпс f11";
            case "desired_fps":return "фпс";
            case "panel_scale":return "размер панели f9 счетчик fps фпс";
            case "reflex":return "задержка latency рефлекс";
            case "display_mode":return "режим экрана fullscreen";
            case "left_stick_curve": case "right_stick_curve":return "геймпад контроллер кривая стика геймпад xbox playstation gamepad response";
            case "left_stick_sensitivity": case "right_stick_sensitivity":return "геймпад контроллер чувствительность стика xbox playstation gamepad";
            case "control1":return "скорость мышь правого стика mouse";
            case "control0":return "мышь сенса sensitivity";
            case "control3":case "control14":return "бегать спринт sprint";
            case "control5":case "control27":return "камера";
            case "control7":return "колесико прокрутка мышь";
            case "control17":return "подтвердить принять";
            case "control19":return "прыгать залезть";
            case "control23":return "приседать сесть";
            case "control54":return "газ ускорение набор скорости throttle keyboard gas ramp W";
            case "control32":return "гудок";
            case "control55":return "нитро ускорение транспорт nitro boost left stick LS";
            case "anti_lag":return "задержка AMD Anti Lag 2 antilag антилаг";
            case "shadow_smoothing":return "мягкие тени фонари сглаживание smooth lamp shadows";
            case "first_person":return "камера в транспорте in vehicles";
            case "experiment16":case "LARP_4K_UI_PLANE":return "интерфейс 4к 4k hud ui";
            case "control36":return "самолет тангаж вперед";
            case "control37":return "самолет тангаж назад";
            case "control38":case "control39":return "самолет крен roll";
            case "control40":return "самолет огонь стрельба fire";
            case "control41":return "самолет шасси gear";
            case "ui0":return "масштаб меню menu scale";
            case "ui1":return "размер шрифта font size";
            case "ui2":return "прозрачность фона background transparency";
            case "ui3":return "цвет акцента accent color";
            case "ui4":return "анимация меню menu animations";
            case "ui5":return "описания параметров setting descriptions";
            case "ui6":return "открыть и скрыть меню toggle menu f10 menu key";
            case "cache":return "проверить размер кеш кэш шейдеров обслуживание check shader cache maintenance";
            case "clean":return "очистить старые шейдеры кеш кэш vsh1 vsh2 обслуживание cleanup after exit maintenance";
        }
        return r.Id=="x4"?"камера":"";
    }
    int Rank(Setting r,string term,string[] words){
        string key;
        bool translated=keyNames.TryGetValue(term,out key);
        if(!translated)key=term;
        bool bind=r.Kind=="bind"||r.Id.StartsWith("p");
        if(bind&&Norm(r.Value).Split(new[]{',',' ','/','+'},StringSplitOptions.RemoveEmptyEntries).Contains(key))return 0;
        if(translated||keyNames.ContainsValue(key)||(term.Length==1&&term[0]>='a'&&term[0]<='z'))return 99;
        var a=r.original;
        bool both=a!=null&&a.Length>=12;
        string title=Norm(r.Title),other=both?Norm(a[english?5:9]):"";
        if(title.StartsWith(term)||other.StartsWith(term))return 1;
        string names=title+" "+other;
        int pad=PadGroup(r);
        if(pad>=0)names+=" геймпад контроллер gamepad controller xbox playstation "+Norm(padRu[pad]+" "+padEn[pad])+(pad>=6?" dualsense":"");
        if(words.All(names.Contains))return 2;
        string keywords=names+" "+Norm(Aliases(r)+" "+r.Key.Replace('_',' '))+(bind?" бинд клавиша bind "+Norm(r.Value):"");
        if(words.All(keywords.Contains))return 3;
        if(!bind&&words.All((keywords+" "+Norm(String.Join(" ",r.Values))).Contains))return 4;
        if(term.Length>2){
            if(r.Page!=Service&&words.All(Norm(nav[r.Page]+" "+enNav[r.Page]).Contains))return 5;
            if(words.All(Norm(r.Help+" "+(both?a[english?8:11]:"")).Contains))return 6;
        }
        return 99;
    }
    void RefreshSearch(bool reset){
        if(!Searching)return;
        var found=pages[Results];
        string old=Current==null?"":Current.Id;
        string term=Norm(query);
        var words=term.Split(new[]{' '},StringSplitOptions.RemoveEmptyEntries);
        found.Clear();
        var actions=new[]{
            new Setting{Page=Service,Id="cache",Key="cache",Title=L("Проверить кэш","Check cache")},
            new Setting{Page=Service,Id="clean",Key="clean",Title=L("Очистить после выхода","Clean up after exit")}
        };
        foreach(var a in actions){
            a.Kind="service";a.Values=new[]{L("Открыть","Open")};
            a.Help=L("Откроется раздел обслуживания. Очистка требует отдельного подтверждения.","Opens Maintenance. Cleanup requires separate confirmation.");
        }
        found.AddRange(pages.Take(8).SelectMany(p=>p).Concat(actions)
            .Select(r=>new {row=r,score=Rank(r,term,words)}).Where(x=>x.score<99)
            .OrderBy(x=>x.score).Select(x=>x.row));
        if(reset){cursor[Results]=top[Results]=0;}
        else {
            int idx=found.FindIndex(r=>r.Id==old);
            if(idx>=0)cursor[Results]=idx;
        }
        AdjustScroll();
    }
    void DrawSearch(DrawingContext dc){
        bool active=searchFocus||Searching;
        Box(dc,472,12,200,40,active?tint:Paint("#FFFFFF",.05),8,active?accent:line);
        var pen=new Pen(active?accent:dim,1.8);
        dc.DrawEllipse(null,pen,new Point(490,31),6.5,6.5);
        dc.DrawLine(pen,new Point(495,36),new Point(500,41));
        if(!Searching&&!searchFocus){
            Text(dc,L("Поиск","Search"),507,12,85,40,14,dim);
            Box(dc,606,22,56,20,Paint("#FFFFFF",.06),4,line);
            Text(dc,"Ctrl+F",606,22,56,20,12,soft,true,TextAlignment.Center);return;
        }
        var text=query;
        while(text.Length>1&&ChoiceBar.Measure(text,16)>128)text=text.Substring(1);
        double width=ChoiceBar.Measure(text,16);
        if(selectQuery)Box(dc,505,20,width+4,24,edge,3);
        Text(dc,text,507,12,132,40,16,white,true);
        if(searchFocus&&!selectQuery)Box(dc,508+width,22,1,20,accent);
        if(Searching)Symbol(dc,11,648,23,18,soft);
    }
    void DrawResultsTitle(DrawingContext dc){
        Text(dc,L("Результаты поиска","Search results"),236,64,390,52,20,white,true);
        Text(dc,L("Найдено  ","Results  ")+List.Count,612,64,182,52,13,dim,false,TextAlignment.Right);
        if(List.Count!=0)return;
        Text(dc,L("Ничего не найдено","No matches"),226,298,578,44,20,white,true,TextAlignment.Center);
        Text(dc,L("Попробуй «бег», Shift или DLSS","Try sprint, Shift or DLSS"),226,342,578,34,16,dim,false,TextAlignment.Center);
    }
    void DrawResultName(DrawingContext dc,Setting r,double y,bool focus){
        int width=LabelWidth(r),font=LabelSize(r);
        var text=new FormattedText(r.Title,Culture,FlowDirection.LeftToRight,focus?heavy:regular,font,focus?white:soft,1.0);
        text.MaxTextWidth=width;text.MaxLineCount=1;text.Trimming=TextTrimming.CharacterEllipsis;
        string part=Norm(query);
        int start=Norm(r.Title).IndexOf(part,StringComparison.Ordinal);
        if(start>=0&&part.Length>0&&start+part.Length<=r.Title.Length)text.SetForegroundBrush(accent,start,part.Length);
        dc.DrawText(text,new Point(236,y+5));
        Symbol(dc,r.Page,236,y+32,14,dim);
        Text(dc,PadGroup(r)>=0?L("Геймпад · ","Gamepad · ")+GroupTitle(PadGroup(r)):r.Page==Service?L("Обслуживание","Maintenance"):L(nav[r.Page],enNav[r.Page]),256,y+27,width-20,24,13,dim);
    }
}
