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
    bool CloseAt(Point p){return p.Y>=22&&p.Y<67&&p.X>=807+AddedWidth&&p.X<853+AddedWidth;}
    internal bool CanMove(Point p){
        return p.Y>=0&&p.Y<87&&p.X>=0&&p.X<PanelWidth&&!SearchAt(p)&&!InHeader(p)&&!LanguageAt(p)&&!CloseAt(p)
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
        baseZoom=Math.Min(1.34,Math.Max(.75,Math.Min(width/1590.0,h/930.0)));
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
            "Show help below the selected setting.","Choose a new key. Press Esc to cancel. On a controller use LB and Menu."};
        for(int i=0;i<list.Count;i++){list[i].Title=labels[i];list[i].Help=hint[i];}
        list[1].Values=Enumerable.Range(15,7).Select(i=>i+" px").ToArray();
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
    bool LanguageAt(Point p){return p.Y>=25&&p.Y<63&&p.X>=700+AddedWidth&&p.X<792+AddedWidth;}
    void DrawHeader(DrawingContext dc){
        for(int i=0;i<3;i++){dc.PushOpacity(.33+i*.33);dc.DrawLine(new Pen(accent,5),new Point(23+i*8,55),new Point(31+i*8,33));dc.Pop();}
        Text(dc,L("НАСТРОЙКИ","SETTINGS"),58,0,158,90,24,white,true,TextAlignment.Left,false,"Bahnschrift");
        Box(dc,PresetLeft,16,PresetWidth,56,Modified?tint:Paint("#FFFFFF",.07),8,dialog!=0||Modified?accent:line);
        if(Modified){
            dc.DrawEllipse(accent,null,new Point(PresetLeft+17,30),3,3);
            Text(dc,L("Изменён · ","Modified · ")+changes.Count,PresetLeft+27,20,PresetWidth-66,20,13,accent,true);
        }else Text(dc,sharedProfiles?L("Общий профиль","Shared profile"):L("Пресеты","Presets"),PresetLeft+14,20,PresetWidth-54,20,12,dim);
        Text(dc,selected==""?(sharedProfiles?L("По умолчанию","Default"):L("Без пресета","No preset")):selected,PresetLeft+14,38,PresetWidth-54,25,16,dialog!=0?accent:white,true);
        Symbol(dc,19,PresetLeft+PresetWidth-32,34,19,accent);
        Box(dc,242,14,1,60,line);
        Box(dc,494,14,1,60,line);
        Symbol(dc,2,514,15,17,dim);Text(dc,cpu,541,11,143,24,14,soft,true);
        Symbol(dc,16,514,36,17,dim);Text(dc,gpu,541,32,143,24,14,soft,true);
        Symbol(dc,17,514,57,17,dim);Text(dc,ram+L(" ГБ ОЗУ"," GB RAM"),541,53,143,24,14,soft,true);
        DrawSearch(dc);
        dc.PushTransform(new TranslateTransform(AddedWidth,0));
        Box(dc,700,25,92,38,Paint("#000000",.24),8,line);
        Box(dc,english?746:704,29,42,30,accent,4);
        Text(dc,"RU",704,29,42,30,13,english?dim:ink,true,TextAlignment.Center);
        Text(dc,"EN",746,29,42,30,13,english?ink:dim,true,TextAlignment.Center);
        Box(dc,812,26,36,36,Paint("#FFFFFF",.05),8,line);Symbol(dc,11,820,34,20,soft);dc.Pop();
    }
}
