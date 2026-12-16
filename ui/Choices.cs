using System;
using System.Linq;
using System.Windows;
using System.Windows.Media;

internal sealed partial class SettingsPanel {
    internal const int PanelWidth=1050;
    internal const int AddedWidth=PanelWidth-870;
    internal const int TrackLeft=601+AddedWidth;
    const int ChoiceRight=PanelWidth-36;
    const int ChoiceMax=540;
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
        static readonly Typeface face=new Typeface(new FontFamily("Segoe UI"),FontStyles.Normal,FontWeights.SemiBold,FontStretches.Normal);
        internal readonly string[] raw,labels;
        internal readonly int[] edges;
        internal readonly int font;
        internal int Left {get{return edges[0]-4;}}
        internal static double Measure(string label,int size){
            return new FormattedText(label,Culture,FlowDirection.LeftToRight,face,size,Brushes.White,1).WidthIncludingTrailingWhitespace;
        }
        internal ChoiceBar(Setting row){
            raw=row.Values;
            labels=raw.Select(s=>ShortLabel(row.Key,s)).ToArray();
            int[] need;
            font=14;
            for(;;){
                int point=font;
                need=labels.Select(v=>Math.Max(36,15+(int)Math.Ceiling(Measure(v,point)))).ToArray();
                if(need.Sum()+8<=ChoiceMax||font==12)break;
                font--;
            }
            int width=Math.Min(ChoiceMax,Math.Max(346,need.Sum()+8));
            edges=new int[need.Length+1];
            int total=need.Sum(),running=0;
            for(int i=0;i<need.Length;i++){
                edges[i]=ChoiceRight-width+4+(int)Math.Round(running+(width-8-total)*i/(double)need.Length);
                running+=need[i];
            }
            edges[need.Length]=ChoiceRight-4;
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
        double y=p.Y-rowY-(cursor[page]-top[page])*rowH-(Searching?9:0);
        return row!=null&&row.Kind=="choice"&&y>=7&&y<43?Options(row).Hit(p.X):-1;
    }
    void HoverChoice(Setting row,int index){
        if(index<0)row=null;
        if(hoverRow==row&&hoverIndex==index)return;
        hoverRow=row;hoverIndex=index;InvalidateVisual();
    }
    void DrawChoices(DrawingContext dc,Setting row,double y,bool focus){
        var bar=Options(row);
        int start=bar.Left;
        Box(dc,start,y+7,ChoiceRight-start,36,Paint("#000000",.26),8,line);
        for(int i=0;i<bar.labels.Length;i++){
            int x=bar.edges[i],w=bar.edges[i+1]-x;
            bool selected=row.At==i,over=focus&&row==hoverRow&&hoverIndex==i;
            if(selected||over)Box(dc,x,y+11,w,28,selected?accent:Paint("#FFFFFF",.08),4);
            if(i>0&&!selected&&row.At!=i-1)Box(dc,x,y+17,1,16,line);
            Text(dc,bar.labels[i],x,y,w,50,bar.font,selected?ink:over?white:soft,true,TextAlignment.Center);
        }
    }
    void ChoiceHelp(DrawingContext dc,Setting row,int textSize){
        int i=hoverRow==row&&hoverIndex>=0&&hoverIndex<row.Values.Length?hoverIndex:row.At;
        string label=row.Values[i]+"  ·  ";
        var t=new FormattedText(label+row.Help,Culture,FlowDirection.LeftToRight,
            new Typeface("Segoe UI"),textSize,soft,1);
        t.SetForegroundBrush(accent,0,label.Length);
        t.SetFontWeight(FontWeights.SemiBold,0,label.Length);
        t.MaxTextWidth=538+AddedWidth;t.MaxTextHeight=92;t.MaxLineCount=3;
        t.Trimming=TextTrimming.CharacterEllipsis;
        dc.DrawText(t,new Point(303,594));
    }
}
