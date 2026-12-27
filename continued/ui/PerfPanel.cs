using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Windows;
using System.Windows.Media;
using System.Runtime.InteropServices;

internal sealed partial class PerfPanel:FrameworkElement {
    readonly Dictionary<string,string> data=new Dictionary<string,string>();
    readonly static CultureInfo ci=CultureInfo.InvariantCulture;
    static readonly Brush white=Ink(255,250,249,247), light=Ink(255,225,224,222), orange=Ink(255,255,146,47),
        glass=Ink(158,22,22,24), edge=Ink(45,255,255,255), shadow=Ink(125,0,0,0);
    static readonly Typeface ui=Face("Segoe UI",FontWeights.Normal), bold=Face("Segoe UI",FontWeights.SemiBold),
        num=Face("Bahnschrift",FontWeights.SemiBold);
    static Typeface Face(string name,FontWeight weight){return new Typeface(new FontFamily(name),FontStyles.Normal,weight,FontStretches.Normal);}
    static Brush Ink(byte a,byte r,byte g,byte b){var v=new SolidColorBrush(Color.FromArgb(a,r,g,b));v.Freeze();return v;}
    static readonly Pen rule=new Pen(edge,1);
    bool full,bottom;
    bool solo,building,english;
    Advisor alert;
    bool persistent;
    ulong done,totalSteps;
    string warning;
    DateTime languageRead;
    internal string Preferences=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"VodkaPC-Continued","ui.ini");
    internal string Phase {get;private set;}
    internal string PhaseDetail {get;private set;}
    internal bool ShowMeter {get;private set;}
    int BannerHeight {get{return (ShowMeter?37:32)+(PhaseDetail==null?0:20)+(warning==null?0:20);}}
    string ProgressLabel(string text){
        switch(text){
            case "Checking the shader cache":
            case "Checking shader cache...":return english?"Checking shader cache…":"Проверка кэша шейдеров…";
            case "Loading shaders from the cache":
            case "Loading shaders from cache...":return english?"Loading shaders from cache":"Загрузка из кэша";
            case "Compiling missing shaders":
            case "Compiling missing shaders...":return english?"Compiling missing shaders":"Компиляция недостающих шейдеров";
            case "Compiling shaders":
            case "Compiling shaders...":return english?"Compiling shaders":"Компиляция шейдеров";
            case "Preparing shaders":return english?"Preparing shaders":"Подготовка шейдеров";
            case "Building pipelines...":return english?"Building pipelines":"Сборка конвейеров";
            case "Preparing pipelines...":return english?"Preparing pipelines":"Подготовка конвейеров";
            case "Finishing up":
            case "Finishing startup...":return english?"Finishing startup":"Завершение запуска";
            default:return text;
        }
    }
    void ReadLanguage(){
        if(DateTime.UtcNow<languageRead)return;
        languageRead=DateTime.UtcNow.AddSeconds(1);
        try{
            var a=File.ReadAllText(Preferences).Trim().Split(',');
            english=a.Length==7&&a[6]=="1";
        }catch(IOException){}catch(UnauthorizedAccessException){}
    }
    int scale;
    [StructLayout(LayoutKind.Sequential)]
    struct Memory {public uint length,load;public ulong physical,available,page,pageFree,virtualSize,virtualFree,extended;}
    [DllImport("kernel32.dll")] static extern bool GlobalMemoryStatusEx(ref Memory info);
    [DllImport("kernel32.dll")] static extern bool GetPhysicallyInstalledSystemMemory(out ulong kib);
    static double Total(){
        ulong kib;
        if(GetPhysicallyInstalledSystemMemory(out kib)&&kib>0)return kib/1048576d;
        var m=new Memory{length=(uint)Marshal.SizeOf(typeof(Memory))};
        return GlobalMemoryStatusEx(ref m)?m.physical/1073741824.0:0;
    }
    readonly double total=Total();
    internal bool Receive(string packet){
        var parts=packet.Split('\t');
        if(parts.Length<4||parts[0]!="F9"||(parts[1]!="0"&&parts[1]!="1"&&parts[1]!="2"&&parts[1]!="3")||!int.TryParse(parts[2],out scale)||scale<75||scale>200)return false;
        full=parts[1]=="3";bottom=parts[1]=="2";data.Clear();
        for(int i=3;i<parts.Length;i++){
            int sep=parts[i].IndexOf('=');
            if(sep>0)data[parts[i].Substring(0,sep)]=parts[i].Substring(sep+1);
        }
        solo=parts[1]=="0";
        var counts=Get("build").Split('/');
        building=counts.Length==2&&ulong.TryParse(counts[0],out done)&&ulong.TryParse(counts[1],out totalSteps)&&done<=totalSteps;
        string info;
        alert=null;persistent=false;
        ReadLanguage();
        if(!full&&data.TryGetValue("notice",out info)){
            persistent=info.StartsWith("bar:");
            alert=Advisor.Read(persistent?info.Substring(4):info,english);
        }
        if(solo&&!building&&alert==null)return false;
        warning=Phase=PhaseDetail=null;
        ShowMeter=false;
        if(building){
            ReadLanguage();
            string stage;
            Phase=data.TryGetValue("phase",out stage)&&stage.Length>0?ProgressLabel(stage)
                :(english?"Preparing shaders":"Подготовка шейдеров");
            if(data.TryGetValue("detail",out stage)&&stage.Length>0)PhaseDetail=ProgressLabel(stage);
            // Enumeration can already report counts while the manifest is incomplete.
            ShowMeter=totalSteps>0&&Get("meter")!="0";
            var p=Get("pressure").Split('/');
            ulong workers;
            if(p.Length==2&&(p[0]=="ram"||p[0]=="commit")&&ulong.TryParse(p[1],out workers)){
                bool ram=p[0]=="ram";
                warning=english?(ram?"Low available RAM":"Low Windows commit")+" · worker limit "+workers
                    :(ram?"Мало ОЗУ":"Мало виртуальной памяти")+" · потоков до "+workers;
            }
        }
        Width=solo?(alert==null?408:440):full?410:522;
        Height=(solo?0:full?308:26)+(building?BannerHeight+(solo?0:full?6:4):0)
            +(alert==null?0:84+(solo&&!building?0:4));
        InvalidateVisual();return true;
    }
    internal Rect Bounds(int x,int y,int w,int h){
        var factor=Math.Min(scale*.01,Math.Min((w-24)/Width,(h-24)/Height));
        var width=Math.Round(Width*factor);
        return new Rect(x+(full?w-width-12:Math.Round((w-width)/2)),y+(full||solo?12:bottom?h-2-Math.Round(Height*factor):2),width,Math.Round(Height*factor));
    }
    string Get(string k){string v;return data.TryGetValue(k,out v)&&v!="-"?v:"—";}
    string Word(string key,int n=0){
        var parts=Get(key).Split(new[]{' '},StringSplitOptions.RemoveEmptyEntries);
        return n<parts.Length?parts[n].Replace('.',','):"—";
    }
    static void Label(DrawingContext d,string s,double x,double mid,double size,Typeface font,Brush color,double limit,bool right=false){
        var t=new FormattedText(s,ci,FlowDirection.LeftToRight,font,size,color,1);
        if(t.Width>limit)t.SetFontSize(size*limit/t.Width);
        var point=new Point(Math.Round(right?x-t.Width:x),Math.Round(mid-t.Height/2));
        t.SetForegroundBrush(shadow);
        d.DrawText(t,new Point(point.X,point.Y+1));
        t.SetForegroundBrush(color);d.DrawText(t,point);
    }
    static void Mark(DrawingContext d,double x,double y){
        for(int i=0;i<3;i++)d.DrawLine(new Pen(Ink((byte)(100+i*75),255,146,47),3),new Point(x+i*5,y+5),new Point(x+i*5+4,y-5));
    }
    static void Split(DrawingContext d,int x,int y1,int y2){
        d.DrawLine(rule,new Point(x+.5,y1),new Point(x+.5,y2));
    }
    protected override void OnRender(DrawingContext d){
        DrawFrame(d);
    }
    internal void DrawFrame(DrawingContext d){
        if(alert!=null){
            double y=bottom?0:Height-84;
            d.PushTransform(new TranslateTransform((Width-440)/2,y));
            d.DrawRoundedRectangle(Ink(204,22,22,24),rule,new Rect(.5,.5,439,83),10,10);
            d.PushClip(new RectangleGeometry(new Rect(0,0,440,84),10,10));
            DrawAdvisor(d,alert,440,true);
            d.Pop();
            d.Pop();
        }
        if(building){
            double y=solo?0:bottom?(alert==null?0:88):full?314:30;
            d.PushTransform(new TranslateTransform(0,y));
            DrawProgress(d);
            d.Pop();
        }
        if(solo)return;
        if(bottom)d.PushTransform(new TranslateTransform(0,Height-26));
        DrawMetrics(d);
        if(bottom)d.Pop();
    }
    void DrawProgress(DrawingContext d){
        d.DrawRoundedRectangle(glass,rule,new Rect(.5,.5,Width-1,BannerHeight-1),8,8);
        if(solo)Mark(d,16,15);
        double x=solo?40:14;
        Label(d,Phase,x,15,14,bold,white,Width-x-(ShowMeter?181:14));
        if(PhaseDetail!=null)Label(d,PhaseDetail,x,34,13,ui,light,Width-x-14);
        if(warning!=null)Label(d,warning,x,PhaseDetail==null?34:54,13,bold,orange,Width-x-14);
        if(!ShowMeter)return;
        var fmt=(NumberFormatInfo)ci.NumberFormat.Clone();
        fmt.NumberGroupSeparator=english?",":"\u00a0";
        string count=done.ToString("N0",fmt)+" / "+totalSteps.ToString("N0",fmt);
        double ratio=(double)done/totalSteps;
        string pct=Math.Floor(ratio*100).ToString(ci)+"%";
        Label(d,count,Width-72,15,14,num,light,106,true);
        Split(d,(int)Width-61,7,23);
        Label(d,pct,Width-14,15,16,num,orange,42,true);
        d.DrawRoundedRectangle(edge,null,new Rect(14,BannerHeight-8,Width-28,3),2,2);
        if(ratio>0)d.DrawRoundedRectangle(orange,null,new Rect(14,BannerHeight-8,(Width-28)*ratio,3),2,2);
    }
    void DrawMetrics(DrawingContext d){
        int r=8;
        d.DrawRoundedRectangle(glass,rule,new Rect(.5,.5,Width-1,full?307:25),r,r);
        string res=Get("Render").Replace("x","×").Replace(">","→");
        string ms=Word("ms")=="—"?"—":Word("ms")+(english?" ms":" мс");
        if(!full){
            Mark(d,16,13);
            Label(d,Word("fps")=="—"?"—":Word("fps")+" FPS",39,13,16,num,white,54);
            Split(d,101,5,21);
            Label(d,"MFG",112,13,12,bold,light,32);
            Label(d,Word("fg"),170,13,16,num,orange,31,true);
            Split(d,180,5,21);
            Label(d,ms,192,13,16,num,white,60);
            Split(d,262,5,21);
            Label(d,"1% low",273,13,12,bold,light,46);
            Label(d,Word("1% low"),349,13,16,num,white,30,true);
            Split(d,360,5,21);
            Label(d,res,511,13,16,num,white,140,true);
            return;
        }
        string unit=english?" GB":" ГБ";
        string game=english?"Game":"Игра";
        for(int i=0;i<2;i++){
            int left=i==0?20:225;
            Label(d,i==0?game:"MFG",left,39,14,bold,light,40);
            string rate=Word(i==0?"fps":"fg");
            Label(d,rate,left+45,34,32,num,i==0?white:orange,75);
            Label(d,"FPS",left+46+Math.Min(rate.Length*18,78),40,12,bold,light,32);
        }
        Split(d,201,16,54);
        Label(d,english?"Render":"Рендер",20,74,13,ui,light,92);
        Label(d,res,390,74,14,num,white,260,true);
        var advice=Advisor.Read(Get("limit"),english);
        string reason=advice.Title;
        if(!english&&(reason=="Видеокарта"||reason=="Процессор"))reason=reason=="Видеокарта"?"Упор в GPU":"Упор в CPU";
        var pen=new Pen(advice.Pressure?spike:orange,1.5);
        d.DrawEllipse(null,pen,new Point(28,103),6,6);d.DrawLine(pen,new Point(28,103),new Point(31,99));
        Label(d,reason,43,103,14,bold,pen.Brush,111);
        double tx=53+Math.Min(111,new FormattedText(reason,ci,FlowDirection.LeftToRight,bold,14,white,1).Width);
        var tip=new FormattedText(advice.Tip,ci,FlowDirection.LeftToRight,ui,12,light,1);
        tip.MaxTextWidth=390-tx;tip.MaxLineCount=2;tip.Trimming=TextTrimming.CharacterEllipsis;
        d.DrawText(tip,new Point(tx,103-tip.Height/2));
        Label(d,english?"Frame time · 12 s":"Время кадра · 12 с",20,135,13,ui,light,230);
        Label(d,ms,390,135,14,num,white,120,true);
        var dash=new Pen(edge,1){DashStyle=DashStyles.Dash};
        for(int i=0;i<3;i++)d.DrawLine(dash,new Point(20,157+i*14),new Point(390,157+i*14));
        string graph=Get("graph");
        var stroke=new Pen(orange,2){LineJoin=PenLineJoin.Round};
        var peak=new Pen(spike,2);
        Point? previous=null;
        for(int i=0;i+1<graph.Length;i+=2){
            byte n;
            if(!byte.TryParse(graph.Substring(i,2),NumberStyles.HexNumber,ci,out n)){previous=null;continue;}
            var pt=new Point(20+370.0*i/Math.Max(2,graph.Length-2),186-38.0*n/255);
            if(previous.HasValue)d.DrawLine(n>167||previous.Value.Y<161?peak:stroke,previous.Value,pt);
            previous=pt;
        }
        Label(d,"1% low",20,210,13,ui,light,48);
        Label(d,Word("1% low")+" FPS",71,210,14,num,white,72);
        Label(d,english?"0.1% low":"0,1% low",155,210,13,ui,light,61);
        Label(d,Word("0.1% low")+" FPS",221,210,14,num,white,69);
        Label(d,english?"Peak":"Пик",297,210,13,ui,light,34);
        Label(d,Word("longest",2)+(english?" ms":" мс"),390,210,14,num,white,55,true);
        d.DrawLine(rule,new Point(20,228),new Point(390,228));
        string budget=Word("DXGI budget"),ram=Word("RAM");
        string[] names={"GPU","CPU","VRAM",english?"RAM":"ОЗУ"};
        string[] readings={Word("GPU"),Word("CPU",2),Word("VRAM",1)+(budget=="—"?"":" / "+budget)+unit,
            ram+(total>0?" / "+Math.Round(total):"")+unit};
        for(int i=0;i<4;i++){
            int x=i%2==0?20:215,y=i<2?248:277;
            DrawChip(d,x,y,i);
            Label(d,names[i],x+23,y,13,bold,light,43);
            Label(d,readings[i],x+175,y,14,num,white,109,true);
        }
    }
    static void DrawChip(DrawingContext d,int x,int y,int i){
        var pen=new Pen(light,1.2);
        d.DrawRoundedRectangle(null,pen,new Rect(x+1,y-5,13,10),1,1);
        if(i==0){d.DrawEllipse(null,pen,new Point(x+5,y),2,2);d.DrawEllipse(null,pen,new Point(x+11,y),1,1);}
        else{
            for(int j=0;j<3;j++){
                double pin=x+4+j*3.5;
                d.DrawLine(pen,new Point(pin,y+5),new Point(pin,y+7));
                if(i==1)d.DrawLine(pen,new Point(pin,y-5),new Point(pin,y-7));
                if(i>1)d.DrawLine(pen,new Point(pin,y-2),new Point(pin,y+2));
            }
            if(i==1)d.DrawRectangle(null,pen,new Rect(x+5,y-2,5,4));
        }
    }
    static readonly Brush spike=Ink(255,255,144,117);
}
