using System;
using System.Linq;
using System.Windows;
using System.Windows.Media;

internal sealed partial class SettingsPanel {
    internal const int PanelWidth=820;
    internal const int AddedWidth=PanelWidth-870;
    internal const int TrackLeft=570;
    const int ChoiceRight=PanelWidth-26;
    const int LabelX=236;
    const int RowWidth=578;
    const int MaxGroup=ChoiceRight-LabelX-34; // gap plus changed marker
    int openIndex=-1;
    internal bool Picking {get{return openIndex>=0;}}
    internal int PickHeight {get{return Math.Min(34,(height-118)/Math.Max(1,Current.Values.Length));}}
    internal int pickY {get{return Math.Max(68,Math.Min(height-50-Current.Values.Length*PickHeight,rowY+rowH*(1+cursor[page]-top[page])));}}
    void CloseChoice(){openIndex=-1;InvalidateVisual();}
    void Pick(int delta){openIndex=(openIndex+delta+Current.Values.Length)%Current.Values.Length;InvalidateVisual();}
    void SelectChoice(Point p,bool accept){
        int i=(int)Math.Floor((p.Y-pickY)/PickHeight);
        bool valid=p.X>=510&&p.X<794&&i>=0&&i<Current.Values.Length;
        if(!accept){if(valid&&openIndex!=i){openIndex=i;InvalidateVisual();}return;}
        CloseChoice();if(valid)SetIndex(i);
    }
    void DrawChoiceList(DrawingContext dc){
        if(!Picking||Current==null)return;
        Box(dc,510,pickY-4,284,Current.Values.Length*PickHeight+8,ink,12,line);
        for(int i=0;i<Current.Values.Length;i++){
            int y=pickY+PickHeight*i;
            if(openIndex==i)Box(dc,516,y,272,PickHeight-1,tint,10);
            Text(dc,Current.Values[i],526,y,254,PickHeight,14,Current.At==i?accent:white,true);
        }
    }
    Setting hoverRow;
    int hoverIndex=-1;

    // Menu values may skip backend-specific choices. Only the captions are
    // shortened. SetIndex still looks up the original code at this position.
    internal static string ShortLabel(string key,string label){
        if(key!="control5" && label.StartsWith("Авто ("))return "Авто";
        if(key!="control5" && label.StartsWith("Auto ("))return "Auto";
        switch(label){
            case "Как в игре":return "Станд.";
            case "Game default":return "Default";
            case "Низкое":return "Низк.";
            case "Среднее":return "Сред.";
            case "Высокое":return "Выс.";
            case "На уровень ниже":return "−1 уровень";
            case "На 2 уровня ниже":return "−2 уровня";
            case "Ультракачество":return "Ультракач.";
            case "Производительность":return "Произв.";
            case "Макс. скорость":return "Макс.";
            case "Выкл. (TAAU)":return "Выкл.";
            case "Off (TAAU)":return "Off";
            case "ultra performance":return "Ultra perf.";
            case "performance":return "Perf.";
            case "ultra quality":return "Ultra Q.";
            case "1 level down":return "−1 level";
            case "2 levels down":return "−2 levels";
            case "rcas":case "cas":return label.ToUpperInvariant();
            case "low":case "medium":case "high":case "ultra":case "native":
            case "balanced":case "quality":case "boost":return Char.ToUpperInvariant(label[0])+label.Substring(1);
            default:return label;
        }
    }

    internal sealed class ChoiceBar {
        internal readonly string[] raw,labels;
        internal readonly int[] edges;
        internal readonly int font;
        internal readonly bool drop;
        internal int Left {get{return drop?ChoiceRight-230:edges[0];}}
        internal static double Measure(string label,int size){
            return new FormattedText(label,Culture,FlowDirection.LeftToRight,heavy,size,Brushes.White,1).WidthIncludingTrailingWhitespace;
        }
        internal ChoiceBar(Setting row){
            raw=row.Values;
            labels=raw.Select(s=>(s.StartsWith("Авто (")||s.StartsWith("Auto ("))?ShortLabel(row.Key,s):s).ToArray();
            int[] need=null;
            int room=MaxGroup-(int)Math.Ceiling(Measure(row.Title,15));
            for(int pass=0;pass<4;pass++){
                font=pass==0?14:13;
                int point=font,pad=pass==0?18:pass==1?14:10;
                if(pass==3)labels=raw.Select(s=>ShortLabel(row.Key,s)).ToArray();
                need=labels.Select(v=>Math.Max(38,pad+(int)Math.Ceiling(Measure(v,point)))).ToArray();
                if(need.Sum()<=room)break;
            }
            drop=need.Sum()>room||row.Key=="upscaler_mode"||labels.Length>6;
            edges=new int[need.Length+1];edges[need.Length]=ChoiceRight;
            for(int i=need.Length-1;i>=0;i--)edges[i]=edges[i+1]-need[i];
        }
        internal int Hit(double x){
            for(int i=0;i<labels.Length;i++)if(x>=edges[i]&&x<edges[i+1])return i;
            return -1;
        }
    }
    internal static ChoiceBar Options(Setting row){
        if(row.Bar==null||row.Bar.raw!=row.Values)row.Bar=new ChoiceBar(row);
        return row.Bar;
    }
    int ValueAt(Setting row,Point p){
        double y=p.Y-rowY-(cursor[page]-top[page])*rowH-(Searching?7:0);
        return row!=null&&row.Kind=="choice"&&!Options(row).drop&&y>=4&&y<38?Options(row).Hit(p.X):-1;
    }
    void HoverChoice(Setting row,int index){
        if(index<0)row=null;
        if(hoverRow==row&&hoverIndex==index)return;
        hoverRow=row;hoverIndex=index;InvalidateVisual();
    }
    void DrawChoices(DrawingContext dc,Setting row,double y,bool focus){
        var bar=Options(row);
        if(bar.drop){
            Text(dc,row.Value,bar.Left,y,210,42,14,white,true,TextAlignment.Right);
            Symbol(dc,19,ChoiceRight-14,y+14,14,accent);
            return;
        }
        for(int i=0;i<bar.labels.Length;i++){
            int x=bar.edges[i],w=bar.edges[i+1]-x;
            bool selected=row.At==i,over=focus&&row==hoverRow&&hoverIndex==i;
            Pill(dc,bar.labels[i],x,y,w,bar.font,selected,over);
        }
    }
    void Pill(DrawingContext dc,string label,double x,double y,double width,int font,bool selected,bool over){
        if(selected||over)Box(dc,x+1,y+7,width-2,28,selected?(over?hotTint:choiceTint):Paint("#FFFFFF",.08),14);
        Text(dc,label,x,y,width,42,font,selected?choiceText:over?white:dim,true,TextAlignment.Center);
    }
    void ChoiceHelp(DrawingContext dc,Setting row,int textSize){
        int i=hoverRow==row&&hoverIndex>=0&&hoverIndex<row.Values.Length?hoverIndex:row.At;
        string title=row.Title;
        if(Options(row).drop||ShortLabel(row.Key,row.Values[i])!=row.Values[i])title+="  ·  "+row.Values[i];
        HelpText(dc,title,row.Help);
    }
}
