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
    static readonly Rect searchBox=new Rect(688,22,178,44);
    static bool SearchAt(Point p){return searchBox.Contains(p);}

    void FocusSearch(bool replace){
        if(dialog!=0||busy||serviceConfirm||waiting!=""||drag||moving)return;
        confirm=false;notice="";gamepad=false;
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
        switch(r.Key){
            case "pc_memory":return "видеопамять vram video memory";
            case "frame_generation":case "frame_generator":return "mfg fg фпс генерация кадров";
            case "upscaler":return "апскейл dlss длсс дилсс";
            case "upscaler_mode":return "dlss dlaa натив режим качества quality mode";
            case "neural_rendering":return "длсс дилсс";
            case "frame_rate":return "фпс лимит fps cap 120 fps 120 фпс";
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
            case "control32":return "гудок";
            case "control36":return "самолет тангаж вперед";
            case "control37":return "самолет тангаж назад";
            case "control38":return "самолет шасси";
            case "ui0":return "масштаб меню menu scale";
            case "ui1":return "размер шрифта font size";
            case "ui2":return "прозрачность фона background transparency";
            case "ui3":return "цвет акцента accent color";
            case "ui4":return "анимация меню menu animations";
            case "ui5":return "описания параметров setting descriptions";
            case "ui6":return "открыть и скрыть меню toggle menu";
            case "cache":return "проверить размер кеш кэш шейдеров обслуживание check shader cache maintenance";
            case "clean":return "очистить старые шейдеры кеш кэш vsh1 vsh2 обслуживание cleanup after exit maintenance";
        }
        return r.Id=="x4"?"камера":"";
    }
    int Rank(Setting r,string term,string[] words){
        string key;
        bool translated=keyNames.TryGetValue(term,out key);
        if(!translated)key=term;
        bool bind=r.Kind=="bind";
        if(bind&&Norm(r.Value).Split(new[]{',',' ','/','+'},StringSplitOptions.RemoveEmptyEntries).Contains(key))return 0;
        if(translated||keyNames.ContainsValue(key)||(term.Length==1&&term[0]>='a'&&term[0]<='z'))return 99;
        var a=r.original;
        bool both=a!=null&&a.Length>=12;
        string title=Norm(r.Title),other=both?Norm(a[english?5:9]):"";
        if(title.StartsWith(term)||other.StartsWith(term))return 1;
        string names=title+" "+other;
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
        Box(dc,688,22,178,44,active?tint:Paint("#FFFFFF",.05),8,active?accent:line);
        var pen=new Pen(active?accent:dim,1.8);
        dc.DrawEllipse(null,pen,new Point(708,43),6.5,6.5);
        dc.DrawLine(pen,new Point(713,48),new Point(718,53));
        if(!Searching&&!searchFocus){
            Text(dc,L("Поиск","Search"),727,22,64,44,16,dim);
            Box(dc,792,32,63,24,Paint("#FFFFFF",.06),4,line);
            Text(dc,"Ctrl + F",792,32,63,24,12,soft,true,TextAlignment.Center);return;
        }
        var text=query;
        while(text.Length>1&&ChoiceBar.Measure(text,16)>101)text=text.Substring(1);
        double width=ChoiceBar.Measure(text,16);
        if(selectQuery)Box(dc,725,32,width+4,24,edge,3);
        Text(dc,text,727,22,108,44,16,white,true);
        if(searchFocus&&!selectQuery)Box(dc,728+width,34,1,20,accent);
        if(Searching)Symbol(dc,11,840,35,18,soft);
    }
    void DrawResultsTitle(DrawingContext dc){
        Text(dc,L("Результаты поиска","Search results"),273,99,500,47,24,white,true);
        Text(dc,L("Найдено  ","Results  ")+List.Count,819,99,190,47,14,dim,false,TextAlignment.Right);
        if(List.Count!=0)return;
        Text(dc,L("Ничего не найдено","No matches"),270,298,750,44,20,white,true,TextAlignment.Center);
        Text(dc,L("Попробуй «бег», Shift или DLSS","Try sprint, Shift or DLSS"),270,342,750,34,16,dim,false,TextAlignment.Center);
    }
    void DrawResultName(DrawingContext dc,Setting r,double y,bool focus){
        int width=r.Kind=="choice"?Options(r).Left-289:410;
        int font=Math.Min(18,size);
        while(font>14&&ChoiceBar.Measure(r.Title,font)>width)font--;
        var text=new FormattedText(r.Title,Culture,FlowDirection.LeftToRight,
            new Typeface(new FontFamily("Segoe UI"),FontStyles.Normal,focus?FontWeights.SemiBold:FontWeights.Normal,FontStretches.Normal),font,focus?white:soft,1.0);
        text.MaxTextWidth=width;text.MaxLineCount=1;text.Trimming=TextTrimming.CharacterEllipsis;
        string part=Norm(query);
        int start=Norm(r.Title).IndexOf(part,StringComparison.Ordinal);
        if(start>=0&&part.Length>0&&start+part.Length<=r.Title.Length)text.SetForegroundBrush(accent,start,part.Length);
        dc.DrawText(text,new Point(277,y+11));
        Symbol(dc,r.Page,277,y+40,14,dim);
        Text(dc,r.Page==Service?L("Обслуживание","Maintenance"):L(nav[r.Page],enNav[r.Page]),297,y+35,width-20,24,13,dim);
    }
}
