using System;
using System.Diagnostics;
using System.IO;
using System.Text;
using System.Linq;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Media.Imaging;
using System.Windows.Input;
using System.Windows.Threading;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Globalization;
using System.Threading;
using System.Management;

[assembly:System.Reflection.AssemblyVersion(PatchVersion.File)]
[assembly:System.Reflection.AssemblyTitle("Vodka · Настройки")]

internal class Setting {
    internal SettingsPanel.ChoiceBar Bar;
    public string Id, Key, Kind, Title, Help;
    public int Page, At;
    public string[] Values;
    public int[] Codes;
    internal string[] original;
    internal void Localize(bool en){
        if(original==null||original.Length<12)return;
        Title=original[en?9:5];Help=original[en?11:8];
        if(Key=="pc_memory")return;
        if(Kind=="display"){
            Title=en?"Display mode":"Режим экрана";
            Help=en?"Exclusive fullscreen is experimental. Enter keeps it for future launches. Esc or 15 seconds without confirmation restores borderless mode.":"Полный экран — экспериментальный режим. Enter сохранит выбор для следующих запусков. Esc или 15 секунд без ответа вернут режим без рамки.";
        }
        Values=original[en?10:7].Split('|').Select(s=>s.Split(new[]{'='},2)[1]).ToArray();
        if(Key.StartsWith("hdr_")&&Kind=="slider"){
            Help=Help.Replace("No effect while HDR10 is inactive.",en?"No effect while HDR10 is inactive.":"Для применения нужен активный HDR10.");
            for(int j=0;j<Values.Length;j++){
                if(Codes[j]==0)Values[j]=en?"Default":"Авто";
                else if(Key=="hdr_peak_brightness"||Key=="hdr_paper_white")Values[j]+=en?" nits":" нит";
            }
        }
        if(Key=="first_person_fov"){
            Title=en?"First-person FOV":"Угол обзора от первого лица";
            Help=en?"Base horizontal field of view at 16:9. Zoom still works.":"Горизонтальный угол обзора при формате 16:9. Приближение камеры сохраняется.";
            for(int i=0;i<Values.Length;i++)Values[i]=Codes[i]==0?(en?"Default":"Авто"):Values[i].Replace(" deg","°");
        }
        if(Key=="upscaler_mode")Title=en?"Quality mode":"Режим качества";
        if(Key=="ray_reconstruction")Title=en?"Ray reconstruction":"Реконструкция лучей";
        if(Key=="frame_generation"&&Kind!="fixed")Help=en?"2× adds one generated frame per rendered frame. Input response depends on the base frame rate.":"При 2× на один исходный кадр приходится один дополнительный. Отклик управления зависит от исходного FPS.";
    }
    public string Value {get {return Values[At];}}
    public static Setting Read(string[] a){
        var choices=a[7].Split('|').Select(s=>s.Split(new[]{'='},2)).ToArray();
        var keys=choices.Select(t=>int.Parse(t[0])).ToArray();
        var item=new Setting {Page=int.Parse(a[1]),Id=a[2],Key=a[3],Kind=a[4],Title=a[5],Help=a[8],
            Values=choices.Select(t=>t[1]).ToArray(),Codes=keys,At=Math.Max(0,Array.IndexOf(keys,int.Parse(a[6])))};
        if(item.Key=="upscaler_mode")item.Title="Режим качества";
        if(item.Key=="ray_reconstruction")item.Title="Реконструкция лучей";
        if(item.Key=="frame_generation"&&item.Kind!="fixed")item.Help="При 2× на один исходный кадр приходится один дополнительный. Отклик управления зависит от исходного FPS.";
        item.original=a;if(item.Key=="first_person_fov")item.Localize(false);return item;
    }
}

internal sealed partial class SettingsPanel:FrameworkElement {
    internal readonly string[] Titles={"Экран","Графика","DLSS и генерация кадров","Освещение и тени","Окружение и транспорт","Управление","Экспериментальные","Интерфейс"};
    readonly string[] nav={"Экран","Графика","DLSS и кадры","Свет и тени","Мир и транспорт","Управление","Эксперименты","Интерфейс"};
    readonly string[] accents={"#FF922F","#46C8FF","#B5A0FF","#FF9075","#FFD065"};
    readonly Geometry[][] icons=Icons.Paths.Select(row=>row.Select(Geometry.Parse).ToArray()).ToArray();
    readonly List<Setting>[] pages=Enumerable.Range(0,10).Select(i=>new List<Setting>()).ToArray();
    readonly List<Setting> incoming=new List<Setting>();
    readonly int[] cursor=new int[10],top=new int[10];
    internal int page=2;
    int[] prefs={25,3,2,0,1,1};
    readonly int[] defaults={25,3,2,0,1,1};
    internal bool motion {get{return prefs[4]!=0;}}
    internal int scale {get{return 75+prefs[0];}}
    int size {get{return 15+prefs[1];}}
    internal int height {get{return prefs[5]!=0?758:652;}}
    const int rowY=157;
    int rowH {get{return Searching?68:51;}}
    int visible {get{return Searching?6:8;}}
    internal string gpu="—",cpu="—",ram="—";
    public Action<string> Send;
    public Action ResizePanel=delegate{};
    string notice="",waiting="";
    bool gamepad,confirm,drag;
    int dragIndex;
    int hotKey=121;
    string file;
    internal List<Setting> List {get{return pages[page];}}
    internal Setting Current {get{return List.Count==0?null:List[cursor[page]];}}
    static readonly CultureInfo Culture=CultureInfo.GetCultureInfo("ru-RU");
    static SolidColorBrush Paint(string hex,double opacity=1){
        var result=new SolidColorBrush((Color)ColorConverter.ConvertFromString(hex)){Opacity=opacity};
        result.Freeze();return result;
    }
    static readonly Brush white=Paint("#FAF9F7"),soft=Paint("#E1E0DE"),dim=Paint("#B9B8B8"),ink=Paint("#161618"),line=Paint("#FFFFFF",.11);
    Brush accent,tint,edge;
    void Theme(){string c=accents[prefs[3]];accent=Paint(c);tint=Paint(c,.13);edge=Paint(c,.40);}
    public SettingsPanel(string settingsFile){
        file=settingsFile;
        ReadPosition();
        if(File.Exists(file)){
            try{
                var a=File.ReadAllText(file).Trim().Split(',').Select(int.Parse).ToArray();
                var max=new[]{75,6,12,4,1,1};
                if(a.Length==6 && a[0]>=0 && a[0]<=15)a[0]*=5;
                if(a.Length==7)english=a[6]==1;
                if((a.Length==6||a.Length==7) && a.Take(6).Select((v,i)=>v>=0&&v<=max[i]).All(v=>v))prefs=a.Take(6).ToArray();
            }catch(Exception){prefs=(int[])defaults.Clone();}
        }
        Width=PanelWidth;Height=height;cursor[2]=4;
        Theme();Interface();
        MouseMove+=MoveMouse;MouseDown+=ClickMouse;
        MouseLeave+=(s,e)=>HoverChoice(null,-1);
        MouseUp+=(s,e)=>{FinishDrag();ReleaseMouseCapture();};
        LostMouseCapture+=(s,e)=>FinishDrag();
        MouseWheel+=(s,e)=>{Wheel(e.Delta);e.Handled=true;};
    }
    void Interface(){
        var list=pages[7];list.Clear();
        Action<string,string,string[],string> add=(title,kind,values,help)=>{
            int i=list.Count;
            list.Add(new Setting{Page=7,Id="u"+i,Kind=kind,Title=title,Key="ui"+i,Values=values,At=i==6?0:prefs[i],Help=help});
        };
        add("Масштаб меню","slider",Enumerable.Range(75,76).Select(i=>i+"%").ToArray(),"Потяни ползунок, чтобы изменить размер меню. Левый верхний угол останется на месте.");
        add("Размер шрифта","slider",Enumerable.Range(15,7).Select(i=>i+" пкс").ToArray(),"Размер подписей и значений в настройках.");
        add("Прозрачность фона","slider",Enumerable.Range(0,13).Select(i=>i*5+"%").ToArray(),"Чем выше значение, тем лучше видна игра за меню.");
        add("Цвет акцента","colors",new[]{"Оранжевый","Голубой","Сиреневый","Коралловый","Янтарный"},"Цвет активной категории, ползунков и выбранных значений.");
        add("Анимация меню","switch",new[]{"Выкл.","Вкл."},"Плавное открытие и закрытие панели.");
        add("Описания параметров","switch",new[]{"Выкл.","Вкл."},"Пояснения к выбранному пункту под списком.");
        add("Открыть и скрыть меню","bind",new[]{KeyInterop.KeyFromVirtualKey(hotKey).ToString()},"Выбери новую клавишу. Esc отменяет назначение. На геймпаде — LB и кнопка меню.");
        if(english)EnglishInterface(list);
    }
    void Save(){
        try {
            Directory.CreateDirectory(Path.GetDirectoryName(file));
            string tmp=file+"."+Guid.NewGuid().ToString("N")+".tmp";
            File.WriteAllText(tmp,String.Join(",",prefs)+(english?",1":",0"));
            if(File.Exists(file))File.Replace(tmp,file,null);else File.Move(tmp,file);
        }catch(Exception e){notice=L("Ошибка сохранения: ","Save failed: ")+e.Message;}
        Theme();Interface();RefreshSearch(false);Height=height;if(ResizePanel!=null)ResizePanel();InvalidateVisual();
    }
    internal void Receive(string text){
        string[] f=text.Split('\t');
        switch(f[0]){
            case "BEGIN":HoverChoice(null,-1);incoming.Clear();ResetComparison();hotKey=int.Parse(f[1]);break;
            case "COMPARE":if(f.Length==3){compared=f[1];stamp=f[2];}break;
            case "DIFF":AppendDifference(f);break;
            case "SYNC":sharedProfiles=f.Length>1&&f[1]=="1";break;
            case "SYNC_ERROR":notice=L("Профиль не синхронизирован. Проверь доступ к папке профилей.","Could not sync profile. Check folder access.");break;
            case "FIND":FocusSearch(true);break;
            case "SHOW":searchFocus=false;selectQuery=false;waiting="";confirm=false;serviceConfirm=false;notice="";dialog=0;busy=false;break;
            case "PRESETS":selected=f[1];names=f.Skip(2).Where(n=>n.Length>0).ToArray();break;
            case "TYPE":if(dialog==2&&!busy)TypeName(int.Parse(f[1]),f[2]=="1");
                else if(searchFocus&&dialog==0)TypeQuery(int.Parse(f[1]),f[2]=="1");break;
            case "SAVED":busy=false;notice=english?PresetResult(f[1]):f[1];dialog=0;break;
            case "PRESET_ERROR":busy=false;error=english?PresetError(f[1]):f[1];if(dialog==0)notice=error;break;
            case "ROW":var entry=Setting.Read(f);entry.Localize(english);incoming.Add(entry);break;
            case "NR":nrStatus=f.Length>1?f[1]:"";break;
            case "FG":if(f.Length==8)frameStatus=f;break;
            case "ADVISOR":if(f.Length==3){usage=f[1];diagnosis=f[2];}break;
            case "END":
                bool firstSnapshot=pages[2].Count==0;
                for(int p=0;p<7;p++)pages[p].Clear();
                foreach(var row in incoming)pages[row.Page].Add(row);
                ArrangeScreen();
                var rr=pages[2].FirstOrDefault(r=>r.Key=="ray_reconstruction");
                if(rr!=null){pages[2].Remove(rr);pages[2].Add(rr);}
                if(firstSnapshot)cursor[2]=Math.Max(0,pages[2].FindIndex(r=>r.Key=="frame_generation"));
                Interface();waiting="";RefreshSearch(false);AdjustScroll();
                if(dialog==6){if(Modified)OpenComparison();else CloseComparison();}
                break;
            case "INPUT":gamepad=f[2]=="1";ActionKey(int.Parse(f[1]));break;
            case "WHEEL":Wheel(int.Parse(f[1]));break;
            case "NOTE":notice=f[1];waiting="";break;
            case "EXPERIMENT_ERROR":notice=L("Не удалось записать параметры запуска. Проверь доступ к experiments.ini.","Could not save launch settings. Check access to experiments.ini.");break;
            case "MODE ERROR":notice=L("Полный экран недоступен. Возврат в режим без рамки.","Exclusive fullscreen unavailable. Returning to borderless mode.");break;
        }
        if(f[0]!="ROW"&&f[0]!="BEGIN")InvalidateVisual();
    }
    void AdjustScroll(){
        cursor[page]=Math.Max(0,Math.Min(List.Count-1,cursor[page]));
        top[page]=Math.Max(0,Math.Min(top[page],List.Count-visible));
        if(cursor[page]<top[page])top[page]=cursor[page];
        if(cursor[page]>=top[page]+visible)top[page]=cursor[page]-visible+1;
    }
    internal void Go(int section){
        HoverChoice(null,-1);
        if(waiting!="")return;
        EndSearch();page=(section+9)%9;confirm=false;serviceConfirm=false;notice="";AdjustScroll();InvalidateVisual();
    }
    internal void Wheel(int amount){
        HoverChoice(null,-1);
        if(drag)return;
        if(dialog!=0){if(dialog==6)ScrollDifference(amount);else if(dialog==1&&names.Length>0)MovePreset(-Math.Sign(amount),names.Length);return;}
        if(waiting!=""||List.Count==0||amount==0)return;
        int delta=-Math.Sign(amount)*Math.Max(1,Math.Abs(amount)/120);
        cursor[page]=Math.Max(0,Math.Min(List.Count-1,cursor[page]+delta));
        top[page]=Math.Max(0,Math.Min(List.Count-visible,top[page]+delta));
        notice="";confirm=false;AdjustScroll();InvalidateVisual();
    }
    internal void SetIndex(int index){
        var r=Current;if(r==null||r.Kind=="fixed"||waiting!=""||HdrLocked(r))return;
        if(r.Kind=="service"){serviceFocus=r.Key=="cache"?0:1;Go(Service);return;}
        if(r.Key=="neural_rendering"&&!IsOn(r)&&(!AvailableModel||Unsupported())){
            notice=NeuralState();InvalidateVisual();return;
        }
        if(r.Kind=="bind"){
            BlurSearch();waiting=r.Id;Send(r.Page==7?"KEY":"SET "+r.Id+" 0");InvalidateVisual();return;
        }
        int i=(index+r.Values.Length)%r.Values.Length;
        if(i==r.At)return;
        r.At=i;
        if(r.Page==7){prefs[pages[7].IndexOf(r)]=i;Save();}
        else Send("SET "+r.Id+" "+r.Codes[i]);
        InvalidateVisual();
    }
    void Change(int dir){
        var r=Current;if(r==null)return;
        if(r.Kind=="display"){
            int current=Math.Max(1,r.At);
            SetIndex(1+(current-1+dir+3)%3);return;
        }
        int next=r.At+dir;
        if(r.Kind=="switch")next=IsOn(r)?r.Values.Length-2:r.Values.Length-1;
        if(r.Kind=="slider")next=Math.Max(0,Math.Min(r.Values.Length-1,next));
        if(r.Kind=="steps"&&next==0)next=dir>0?1:r.Values.Length-1;
        if(r.Kind=="steps"&&next>=r.Values.Length)next=1;
        SetIndex(next);
    }
    bool IsOn(Setting r){return r.Value=="Вкл."||r.Value.Contains("(Вкл.)")||r.Value.Equals("on",StringComparison.OrdinalIgnoreCase)||r.Value.ToLowerInvariant().Contains("(on)");}
    void ResetSection(){
        if(!confirm){confirm=true;notice=L("Сбросить раздел? Нажми ещё раз или Enter. Esc — отмена.","Reset this section? Press Enter to confirm or Esc to cancel.");InvalidateVisual();return;}
        confirm=false;notice="";
        if(page==7){prefs=(int[])defaults.Clone();Save();Send("DEFAULTKEY");}
        else Send("RESET "+page);
        InvalidateVisual();
    }
    internal void ActionKey(int action){
        HoverChoice(null,-1);
        if(waiting!=""||drag||moving)return;
        if(dialog!=0){PresetAction(action);return;}
        if(serviceConfirm){ServiceKey(action);return;}
        if((action&32)!=0&&(Searching||searchFocus)){EndSearch();return;}
        if(Searching&&(action&192)!=0){Go(order[(Array.IndexOf(order,returnPage)+((action&64)!=0?8:1))%9]);return;}
        if(searchFocus&&(action&31)!=0)BlurSearch();
        if(page==Service){ServiceKey(action);return;}
        if(!Searching&&(action&1)!=0&&cursor[page]==0){OpenPresets();return;}
        if(confirm && (action&16)!=0){ResetSection();return;}
        bool cancel=confirm;confirm=false;notice="";
        if((action&32)!=0){if(!cancel)Send("CLOSE");}
        else if((action&64)!=0)Go(order[(Array.IndexOf(order,page)+8)%9]);
        else if((action&128)!=0)Go(order[(Array.IndexOf(order,page)+1)%9]);
        else if(List.Count>0 && (action&3)!=0){
            cursor[page]=(cursor[page]+List.Count+((action&1)!=0?-1:1))%List.Count;AdjustScroll();
        }else if((action&4)!=0)Change(-1);
        else if((action&24)!=0)Change(1);
        InvalidateVisual();
    }
    int RowAt(Point p){
        if(p.X<265||p.X>846+AddedWidth||p.Y<rowY||p.Y>=rowY+rowH*visible)return -1;
        int i=top[page]+(int)((p.Y-rowY)/rowH);return i<List.Count?i:-1;
    }
    int NavAt(Point p){
        if(p.X<12||p.X>230)return -1;
        foreach(int i in order){int y=NavY(i);if(p.Y>=y&&p.Y<y+51)return i;}
        return -1;
    }
    int NavY(int i){return i==7?height-131:107+(i==Service?7:i)*55;}
    void DragSlider(double x){
        var r=Current;if(r==null||r.Kind!="slider"||cursor[page]!=dragIndex)return;
        double pct=Math.Min(1,Math.Max(0,(x-TrackLeft)/145));
        int min=r.Id.StartsWith("g")?1:0;
        SetIndex(min+(int)Math.Round(pct*(r.Values.Length-1-min)));
    }
    void MoveMouse(object sender,MouseEventArgs e){
        var p=e.GetPosition(this);
        var screen=PointToScreen(p);
        if(moving){MoveTo(screen.X,screen.Y);return;}
        PointerMove(p,screen.X);
    }
    internal void PointerMove(Point p,double screenX){
        if(drag){if(sizing)ScaleMove(screenX);else DragSlider(p.X);return;}
        if(SearchAt(p)&&dialog==0&&!serviceConfirm){Cursor=Cursors.IBeam;return;}
        if(CanMove(p)){HoverChoice(null,-1);Cursor=Cursors.SizeAll;return;}
        if(serviceConfirm||page==Service&&(scanButton.Contains(p)||cleanButton.Contains(p))){Cursor=Cursors.Hand;return;}
        if(dialog!=0||InHeader(p)||LanguageAt(p)){HoverChoice(null,-1);Cursor=Cursors.Hand;return;}
        int idx=RowAt(p);Cursor=idx>=0||NavAt(p)>=0||p.X>695+AddedWidth&&p.Y>height-60||p.X>803+AddedWidth&&p.Y<86?Cursors.Hand:Cursors.Arrow;
        if(idx>=0&&waiting==""&&idx!=cursor[page]){cursor[page]=idx;confirm=false;notice="";gamepad=false;InvalidateVisual();}
        HoverChoice(Current,idx<0?-1:ValueAt(Current,p));
    }
    void ClickMouse(object sender,MouseButtonEventArgs e){
        var p=e.GetPosition(this);
        var screen=PointToScreen(p);
        PointerDown(p,screen.X,e.ChangedButton,false,screen.Y);
    }
    internal void PointerDown(Point p,double screenX,MouseButton button,bool embedded,double screenY=0){
        if(moving)return;
        if(waiting!=""){
            if(Current!=null&&Current.Page!=7)Send("MOUSE "+(button==MouseButton.Left?1:button==MouseButton.Right?2:button==MouseButton.Middle?4:button==MouseButton.XButton1?5:6));
            return;
        }
        gamepad=false;
        if(serviceConfirm){
            if(button==MouseButton.Right)ServiceReply(false);
            else if(button==MouseButton.Left)ServiceClick(p);
            return;
        }
        if(dialog==0&&SearchAt(p)&&button==MouseButton.Left){
            if(Searching&&p.X>=837)EndSearch();else FocusSearch(false);
            return;
        }
        BlurSearch();
        if(LanguageAt(p)&&!busy){HoverChoice(null,-1);SetMenuLanguage(p.X>=746+AddedWidth);return;}
        if(dialog!=0){PresetClick(p,button==MouseButton.Right);return;}
        if(InHeader(p)){OpenPresets();return;}
        if(CloseAt(p)){Send("CLOSE");return;}
        if(button==MouseButton.Left&&CanMove(p)){
            if(embedded||CaptureMouse())BeginMove(screenX,screenY);
            return;
        }
        if(!Searching&&page!=Service&&p.Y>height-60&&p.X>680+AddedWidth){ResetSection();return;}
        if(button==MouseButton.Right){ActionKey(32);return;}
        int category=NavAt(p);if(category>=0){Go(category);return;}
        if(page==Service){if(button==MouseButton.Left)ServiceClick(p);return;}
        int idx=RowAt(p);if(idx<0)return;
        cursor[page]=idx;confirm=false;notice="";var r=Current;
        if(HdrLocked(r)||r.Kind=="fixed"){InvalidateVisual();return;}
        if(r.Kind=="choice"){
            int choice=ValueAt(r,p);
            HoverChoice(r,choice);
            if(choice>=0)SetIndex(choice);
            InvalidateVisual();return;
        }
        double local=p.X-AddedWidth;
        if(r.Kind=="slider"&&local>=589){
            dragIndex=idx;drag=embedded||CaptureMouse();
            if(r.Key=="ui0"&&drag)ScaleStart(screenX,p.X);else DragSlider(p.X);
        }
        else if(r.Kind=="display"&&local>=525){SetIndex(local<623?1:local<710?2:3);}
        else if(r.Kind=="colors"&&local>=664)SetIndex(Math.Max(0,Math.Min(4,(int)((local-664)/35))));
        else if(r.Kind=="steps"&&local>=610){int n=r.Values.Length-1;SetIndex(Math.Min(n,1+(int)((local-610)*n/224)));}
        else Change(local>=609&&local<706?-1:1);
        InvalidateVisual();
    }
    static void Box(DrawingContext dc,double x,double y,double w,double h,Brush fill,double radius=0,Brush stroke=null){
        dc.DrawRoundedRectangle(fill,stroke==null?null:new Pen(stroke,1),new Rect(x,y,w,h),radius,radius);
    }
    static void Text(DrawingContext dc,string text,double x,double y,double width,double height,double font,Brush color,bool bold=false,TextAlignment align=TextAlignment.Left,bool wrap=false,string face="Segoe UI"){
        if(String.IsNullOrEmpty(text))return;
        var t=new FormattedText(text,Culture,FlowDirection.LeftToRight,new Typeface(new FontFamily(face),FontStyles.Normal,bold?FontWeights.SemiBold:FontWeights.Normal,FontStretches.Normal),font,color,1.0);
        t.MaxTextWidth=width;t.MaxTextHeight=height;t.MaxLineCount=wrap?3:1;t.Trimming=TextTrimming.CharacterEllipsis;t.TextAlignment=align;
        dc.DrawText(t,new Point(x,y+Math.Max(0,(height-t.Height)/2)));
    }
    void Symbol(DrawingContext dc,int n,double x,double y,double sz,Brush brush){
        dc.PushTransform(new TranslateTransform(x,y));dc.PushTransform(new ScaleTransform(sz/24,sz/24));
        var pen=new Pen(brush,1.85){StartLineCap=PenLineCap.Round,EndLineCap=PenLineCap.Round,LineJoin=PenLineJoin.Round};
        foreach(var g in icons[n])dc.DrawGeometry(null,pen,g);dc.Pop();dc.Pop();
    }
    void RenderRow(DrawingContext dc,Setting r,double y,bool focus){
        if(focus)Box(dc,265,y,581+AddedWidth,rowH-1,tint,6,edge);
        else Box(dc,277,y+rowH-1,559+AddedWidth,1,line);
        if(Searching){DrawResultName(dc,r,y,focus);y+=9;}
        if(r.Kind=="choice"){
            int width=Options(r).Left-289;
            int labelSize=size;
            while(labelSize>14&&ChoiceBar.Measure(r.Title,labelSize)>width)labelSize--;
            if(!Searching)Text(dc,r.Title,277,y,width,50,labelSize,focus?white:soft,focus,TextAlignment.Left,true);
            DrawChoices(dc,r,y,focus);return;
        }
        if(!Searching)Text(dc,r.Title,277,y,412,50,size,focus?white:soft,focus,TextAlignment.Left,true);
        dc.PushTransform(new TranslateTransform(AddedWidth,0));
        var val=r.Value;
        if(r.Kind=="display"){
            Box(dc,525,y+7,309,36,Paint("#000000",.26),8,line);
            var labels=english?new[]{"Borderless","Windowed","Fullscreen"}:new[]{"Без рамки","Оконный","Полный экран"};
            int[] edges={525,623,710,834};
            for(int i=0;i<3;i++){
                int x=edges[i],w=edges[i+1]-x;
                bool selected=Math.Max(1,r.At)==i+1;
                if(selected)Box(dc,x+3,y+10,w-6,30,accent,5);
                Text(dc,labels[i],x,y,w,50,14,selected?ink:soft,true,TextAlignment.Center);
            }
        }else if(r.Kind=="switch"){
            bool on=IsOn(r);Box(dc,787,y+13,42,24,on?accent:Paint("#FFFFFF",.23),12);
            dc.DrawEllipse(on?ink:white,null,new Point(on?817:799,y+25),9,9);
            if(r.Key=="neural_rendering")Text(dc,NeuralState(),601,y,173,50,13,nrStatus.StartsWith("Active at ")?accent:dim,false,TextAlignment.Right);
            else if(r.Id.StartsWith("x"))Text(dc,L("Перезапуск","Restart"),644,y,130,50,13,dim,false,TextAlignment.Right);
            else if(r.Id.StartsWith("g")&&r.At==0&&r.Codes[0]==0)Text(dc,L("Авто","Auto"),704,y,72,50,14,dim,false,TextAlignment.Right);
        }else if(r.Kind=="steps"){
            int n=r.Values.Length-1;
            Box(dc,610,y+7,224,36,Paint("#000000",.26),8,line);
            for(int i=1;i<=n;i++){
                double w=224.0/n,x=610+(i-1)*w;
                bool selected=r.At==i||(r.At==0&&i==1);
                if(selected)Box(dc,x+3,y+10,w-6,30,accent,5);
                Text(dc,r.Values[i],x,y,w,50,15,selected?ink:soft,true,TextAlignment.Center);
            }
        }else if(r.Kind=="slider"){
            int first=r.Id.StartsWith("g")?1:0;
            int at=r.At;
            if(at==0&&first==1){
                if(r.Key.StartsWith("hdr_"))at=r.Key=="hdr_peak_brightness"?7:r.Key=="hdr_paper_white"?4:11;
                else at=Math.Max(1,Array.FindIndex(r.Values,1,t=>r.Value.Contains("("+t+")")));
            }
            double f=(double)(at-first)/Math.Max(1,r.Values.Length-1-first);
            if(sizing&&r.Key=="ui0")f=(PreviewScale-75)/75;
            Box(dc,601,y+23,145,5,Paint("#FFFFFF",.2),3);
            Box(dc,601,y+23,145*f,5,accent,3);
            dc.DrawEllipse(white,null,new Point(601+145*f,y+25),8,8);
            if(val.StartsWith("Авто (")||val.StartsWith("Auto ("))val=val.Substring(6).TrimEnd(')');
            Text(dc,val,749,y,80,50,Math.Min(size,16),accent,true,TextAlignment.Right,false,"Consolas");
        }else if(r.Kind=="colors"){
            for(int i=0;i<5;i++){
                var c=Paint(accents[i]);var p=new Point(681+i*35,y+25);
                dc.DrawEllipse(c,null,p,12,12);
                if(i==r.At){dc.DrawEllipse(null,new Pen(c,2),p,15,15);Symbol(dc,14,p.X-8,p.Y-8,16,ink);}
            }
        }else if(r.Kind=="bind"||r.Kind=="service"){
            var label=waiting==r.Id?L("Нажми клавишу…","Press a key…"):val;
            double w=Math.Max(60,Math.Min(226,label.Length*9+22));
            Box(dc,829-w,y+9,w,32,Paint("#FFFFFF",.08),5,waiting==r.Id?accent:line);
            Text(dc,label,829-w,y,w,50,15,white,true,TextAlignment.Center);
        }else{
            if(r.Kind=="fixed")Symbol(dc,15,805,y+16,18,dim);
            if(val=="Авто (DLSS или FSR)")val="Авто";
            Text(dc,val,636,y,172,50,Math.Min(size,17),focus?accent:white,true,TextAlignment.Center,true);
        }
        dc.Pop();
    }
    protected override void OnRender(DrawingContext dc) {
        base.OnRender(dc);
        DrawFrame(dc);
    }
    internal void DrawFrame(DrawingContext dc) {
        int h=height;
        dc.PushClip(new RectangleGeometry(new Rect(0,0,PanelWidth,h),16,16));
        Box(dc,0,0,PanelWidth,h,Paint("#1B1B1E",1-prefs[2]*.05),16);
        Box(dc,0,0,PanelWidth,87,new LinearGradientBrush(((SolidColorBrush)tint).Color,Colors.Transparent,0){Opacity=.13});
        Box(dc,0,87,242,h-148,Paint("#0A0A0B",.30));Box(dc,242,87,1,h-148,line);
        Box(dc,0,86,PanelWidth,1,line);Box(dc,0,h-61,PanelWidth,61,Paint("#0A0A0B",.4));Box(dc,0,h-61,PanelWidth,1,line);
        DrawHeader(dc);
        foreach(int i in order){
            int y=NavY(i);if(i==page){Box(dc,12,y,218,51,tint,8);Box(dc,12,y+12,3,27,accent,2);}
            Symbol(dc,i,25,y+15,21,i==page?accent:dim);
            Text(dc,i==Service?L("Обслуживание","Maintenance"):L(nav[i],enNav[i]),57,y,170,51,Math.Min(size,17),i==page?accent:soft,true,TextAlignment.Left,true);
        }
        if(page==Service)DrawService(dc);
        else {
        if(Searching)DrawResultsTitle(dc);
        else Text(dc,L(Titles[page],enTitles[page]),273,99,555,47,24,white,true);
        if(!Searching&&List.Count>visible)Text(dc,(cursor[page]+1)+" / "+List.Count,735+AddedWidth,99,96,47,14,dim,false,TextAlignment.Right);
        for(int i=0;i<visible && top[page]+i<List.Count;i++){
            var item=List[top[page]+i];
            bool locked=HdrLocked(item);
            if(locked)dc.PushOpacity(.48);
            if(item.Key=="pc_memory")DrawBudget(dc,rowY+i*rowH,cursor[page]==i+top[page]);
            else RenderRow(dc,item,rowY+i*rowH,cursor[page]==i+top[page]);
            if(locked)dc.Pop();
            if(Marked(item))dc.DrawEllipse(accent,null,new Point(270,rowY+i*rowH+25),3,3);
        }
        if(List.Count>visible){
            double length=408.0*visible/List.Count;
            Box(dc,856+AddedWidth,rowY,3,408,line,2);Box(dc,856+AddedWidth,rowY+408.0*top[page]/List.Count,3,length,accent,2);
        }
        if(prefs[5]!=0){
            Box(dc,267,580,578+AddedWidth,1,line);Symbol(dc,9,274,598,19,accent);
            if(Current!=null&&Current.Key=="pc_memory")Text(dc,Advisor.Read(diagnosis,english).Tip,303,584,538+AddedWidth,99,Math.Min(16,size),soft,false,TextAlignment.Left,true);
            else if(Current!=null&&(Current.Key=="frame_generation"||Current.Key=="frame_generator"))DrawGenerationHelp(dc,Current);
            else if(Current!=null&&Current.Kind=="choice")ChoiceHelp(dc,Current,Math.Min(16,size));
            else Text(dc,Current==null?"":IsNeural(Current)?NeuralHelp(Current):Current.Help,303,584,538+AddedWidth,99,Math.Min(16,size),soft,false,TextAlignment.Left,true);
        }
        }
        string message=waiting!=""?L("Нажми клавишу. Esc — отменить.","Press a key. Esc to cancel."):notice;
        if(message!="")Text(dc,message,24,h-60,645,58,15,accent,true,TextAlignment.Left,true);
        else {
            double x=24;
            foreach(var pair in new[]{new[]{gamepad?"LB / RB":"Tab",L("Раздел","Section")},new[]{"↑  ↓",L("Выбор","Select")},new[]{"←  →",L("Изменить","Change")},new[]{gamepad?"B":"Esc",Searching?L("Очистить поиск","Clear search"):L("Закрыть","Close")}}){
                double w=pair[0].Length*8+14;Box(dc,x,h-43,w,25,Paint("#FFFFFF",.08),5,Paint("#FFFFFF",.22));
                Text(dc,pair[0],x,h-60,w,59,13,white,true,TextAlignment.Center);x+=w+8;
                Text(dc,pair[1],x,h-60,130,59,14,soft);x+=pair[1].Length*8+24;
            }
        }
        if(Searching)Text(dc,L("Ctrl+F   Поиск","Ctrl+F   Search"),850,h-60,170,59,14,dim,false,TextAlignment.Right);
        else if(page!=Service){
            Symbol(dc,10,690+AddedWidth,h-39,17,dim);Text(dc,confirm?L("Подтвердить","Confirm"):L("Сбросить раздел","Reset section"),716+AddedWidth,h-60,148,59,14,dim);
        }
        DrawPresets(dc);
        if(serviceConfirm)DrawServiceConfirm(dc);
        dc.Pop();Box(dc,1,1,PanelWidth-2,h-2,null,16,Paint("#FFFFFF",.18));
    }
}
