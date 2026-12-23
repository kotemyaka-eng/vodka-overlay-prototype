using System;
using System.Collections.Generic;
using System.Linq;
using System.IO;
using System.Windows;
using System.Windows.Media;

internal sealed partial class SettingsPanel {
    internal bool english,sizing;
    internal bool moving;
    double offsetX=12,offsetY=12,fromX,fromY,grabX,grabY,roomX=12,roomY=12;
    string PositionFile {get{return file+".position";}}
    static double ClampOffset(double value,double room){return Math.Max(12,Math.Min(room,value));}
    void ReadPosition(){
        try {
            var a=File.ReadAllText(PositionFile).Trim().Split(',');
            int x,y;
            if(a.Length==2&&int.TryParse(a[0],out x)&&int.TryParse(a[1],out y)){
                offsetX=Math.Max(12,x);offsetY=Math.Max(12,y);
            }
        }catch(IOException){}catch(UnauthorizedAccessException){}
    }
    bool CloseAt(Point p){return new Rect(772,12,36,40).Contains(p);}
    internal bool CanMove(Point p){
        return p.Y>=0&&p.Y<64&&p.X>=0&&p.X<PanelWidth&&!SearchAt(p)&&!InHeader(p)&&!LanguageAt(p)&&!CloseAt(p)
            &&dialog==0&&!serviceConfirm&&waiting=="";
    }
    void BeginMove(double x,double y){
        moving=true;grabX=x;grabY=y;
        fromX=ClampOffset(offsetX,roomX);fromY=ClampOffset(offsetY,roomY);
    }
    internal void MoveTo(double x,double y){
        if(!moving)return;
        offsetX=ClampOffset(Math.Round(fromX+x-grabX),roomX);
        offsetY=ClampOffset(Math.Round(fromY+y-grabY),roomY);
        ResizePanel();
    }
    void SavePosition(){
        try{
            Directory.CreateDirectory(Path.GetDirectoryName(file));
            string tmp=PositionFile+"."+Guid.NewGuid().ToString("N")+".tmp";
            File.WriteAllText(tmp,((int)offsetX)+","+((int)offsetY));
            if(File.Exists(PositionFile))File.Replace(tmp,PositionFile,null);else File.Move(tmp,PositionFile);
        }catch(Exception){notice=L("Не удалось сохранить положение окна.","Could not save window position.");}
    }
    double baseZoom=1,limit=2,startX,origin,dragBase,dragLimit,preview;
    internal double PreviewScale {get{return sizing?preview:scale;}}
    internal Rect GameBounds(int x,int y,int width,int h){
        baseZoom=Math.Min(1.1,Math.Max(.75,Math.Min(width/1760.0,h/990.0)));
        limit=Math.Min((width-24)/(double)PanelWidth,(h-24)/(double)height);
        double factor=Math.Min(baseZoom*PreviewScale/100,limit);
        double w=Math.Round(PanelWidth*factor),ph=Math.Round(height*factor);
        roomX=width-w-12;roomY=h-ph-12;
        return new Rect(x+ClampOffset(offsetX,roomX),y+ClampOffset(offsetY,roomY),w,ph);
    }
    // Project the thumb from the original screen coordinates. Invert that
    // monotone curve instead of sampling local positions as the window resizes.
    double Thumb(double percent){
        return (TrackLeft+145*(percent-75)/75)*Math.Min(dragBase*percent/100,dragLimit);
    }
    internal void ScaleStart(double screenX,double localX){
        drag=true;sizing=true;startX=screenX;dragBase=baseZoom;dragLimit=limit;
        var old=scale;
        double thumb=TrackLeft+145*(old-75)/75.0;
        var start=Math.Abs(localX-thumb)<11?old:Math.Max(75,Math.Min(150,75+75*(localX-TrackLeft)/145));
        origin=Thumb(start);
        ScaleMove(screenX);
    }
    internal void ScaleMove(double screenX){
        if(!sizing)return;
        double x=origin+(screenX-startX),lo=75,hi=150;
        for(int i=0;i<20;i++){
            double mid=(lo+hi)*.5;
            if(Thumb(mid)<x)lo=mid;else hi=mid;
        }
        double next=(lo+hi)*.5;
        if(Math.Abs(next-preview)<.0001 && prefs[0]==(int)Math.Round(next)-75)return;
        preview=next;
        prefs[0]=(int)Math.Round(next)-75;
        pages[7][0].At=prefs[0];
        ResizePanel();InvalidateVisual();
    }
    internal void FinishDrag(){
        if(moving){moving=false;SavePosition();}
        drag=false;
        if(sizing){sizing=false;preview=0;Save();}
    }
    internal string L(string ru,string en){return english?en:ru;}
    readonly string[] enTitles={"Display","Graphics","DLSS & frame generation","Lighting & shadows","World & vehicles","Controls","Experimental","Interface"};
    readonly string[] enNav={"Display","Graphics","DLSS & frames","Light & shadows","World & vehicles","Controls","Experimental","Interface"};
    void EnglishInterface(List<Setting> list){
        string[] labels={"Menu scale","Font size","Background transparency","Accent color","Menu animations","Setting descriptions","Toggle menu"};
        string[] hint={"Drag the slider to resize the menu. The top-left corner stays in place.",
            "Adjusts label and value size.","Higher values reveal more of the game behind the menu.",
            "Color of highlights, sliders and selected controls.","Fade the menu in and out.",
            "Show help below the selected setting.","Choose a new key. Press Esc to cancel. On a controller use View + Menu or LB + Menu."};
        for(int i=0;i<list.Count;i++){list[i].Title=labels[i];list[i].Help=hint[i];}
        list[1].Values=Enumerable.Range(12,7).Select(i=>i+" px").ToArray();
        list[3].Values=new[]{"Orange","Blue","Purple","Coral","Amber"};
        list[4].Values=list[5].Values=new[]{"Off","On"};
    }
    internal void SetMenuLanguage(bool en){
        if(english==en)return;
        english=en;notice=error="";confirm=false;
        foreach(var row in pages.Take(7).SelectMany(p=>p))row.Localize(en);
        Save();
    }
    string PresetResult(string note){
        if(dialog==6)return "Selected settings applied. Some changes may require a restart.";
        if(dialog==5)return "Preset deleted. Current settings are unchanged.";
        if(dialog==4)return note.Contains("Пропущено")?"Preset applied. Incompatible settings were skipped.":"Preset applied. Some changes may require a restart.";
        return "Preset saved.";
    }
    string PresetError(string note){
        if(note.Contains("изменились"))return "Settings changed. Reopen the comparison.";
        if(note.Contains("занято"))return "This name is already in use.";
        if(note.Contains("не найден"))return "Preset not found.";
        if(note.Contains("повреждён"))return "Invalid preset file.";
        if(note.Contains("Название"))return "Use up to 24 letters, numbers and spaces.";
        return "Could not update the preset. Check file access and try again.";
    }
    bool LanguageAt(Point p){return new Rect(684,12,80,40).Contains(p);}
    void DrawHardware(DrawingContext dc){
        int y=NavY(7)-80;
        Box(dc,8,y,193,1,line);
        string unit=L(" ГБ"," GB");
        for(int i=0;i<3;i++)Symbol(dc,16+(i==1?-14:i==2?1:0),18,y+13+21*i,15,i==0?accent:dim);
        double width=Math.Max(140,Math.Min(150,new FormattedText(cpu,Culture,FlowDirection.LeftToRight,hardware,13,dim,1).Width));
        string[] words=gpu.Split(new[]{' '},StringSplitOptions.RemoveEmptyEntries);
        double total=words.Sum(s=>new FormattedText(s,Culture,FlowDirection.LeftToRight,hardware,13,white,1).Width);
        if(words.Length>=3&&total+3*(words.Length-1)<=width&&width-total<32){
            double x=41;
            foreach(string word in words){
                var text=new FormattedText(word,Culture,FlowDirection.LeftToRight,hardware,13,white,1);
                dc.DrawText(text,new Point(x,y+20-text.Height/2));
                x+=text.Width+(width-total)/(words.Length-1);
            }
        }else Text(dc,gpu,41,y+9,width,22,13,white,true,TextAlignment.Left,false,"Inter");
        Text(dc,cpu,41,y+30,150,22,13,dim,true,TextAlignment.Left,false,"Inter");
        var video="VRAM "+vram+unit;
        var memory=L("ОЗУ ","RAM ")+ram+unit;
        var a=new FormattedText(video,Culture,FlowDirection.LeftToRight,hardware,12,soft,1);
        var b=new FormattedText(memory,Culture,FlowDirection.LeftToRight,hardware,12,soft,1);
        if(a.Width+b.Width+10>width){
            double font=12*(width-10)/(a.Width+b.Width);
            a.SetFontSize(font);b.SetFontSize(font);
        }
        dc.DrawText(a,new Point(41,y+62-a.Height/2));
        dc.DrawText(b,new Point(41+width-b.Width,y+62-b.Height/2));
        Box(dc,Math.Round(41+(width+a.Width-b.Width)/2),y+56,1,12,line);
    }
    void DrawHeader(DrawingContext dc){
        for(int i=0;i<3;i++){dc.PushOpacity(.33+i*.33);dc.DrawLine(new Pen(accent,5),new Point(18+i*9,42),new Point(26+i*9,21));dc.Pop();}
        Text(dc,L("Настройки","Settings"),59,0,145,64,20,white,true);
        Box(dc,PresetLeft,12,PresetWidth,40,Modified?tint:Paint("#FFFFFF",.06),10);
        Symbol(dc,1,222,24,16,accent);
        string name=selected==""?(sharedProfiles?L("По умолчанию","Default"):L("Без пресета","No preset")):selected;
        Text(dc,name,248,12,Modified?124:160,40,14,dialog!=0?accent:white,true);
        if(Modified)Text(dc,"• "+changes.Count,373,12,40,40,13,accent,true,TextAlignment.Right);
        Symbol(dc,19,420,24,16,soft);
        DrawSearch(dc);
        Box(dc,684,12,80,40,Paint("#FFFFFF",.07),8);
        Box(dc,english?724:687,15,37,34,Paint("#FFFFFF",.11),6);
        Text(dc,"RU",687,15,37,34,13,english?dim:white,true,TextAlignment.Center);
        Text(dc,"EN",724,15,37,34,13,english?white:dim,true,TextAlignment.Center);
        Symbol(dc,11,780,22,20,soft);
    }
}
