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
    int size {get{return 12+prefs[1];}}
    internal int height {get{return prefs[5]!=0?656:580;}}
    const int rowY=116;
    int rowH {get{return Searching?56:42;}}
    int visible {get{return Searching?7:10;}}
    internal string gpu="—",vram="—",cpu="—",ram="—";
    public Action<string> Send;
    public Action ResizePanel=delegate{};
    string notice="",waiting="";
    bool gamepad,confirm,drag;
    int dragIndex;
    int hotKey=121;
    string file;
    internal List<Setting> List {get{return DeviceBar?deviceRows:pages[page];}}
    internal Setting Current {get{return List.Count==0?null:List[cursor[page]];}}
    static readonly CultureInfo Culture=CultureInfo.GetCultureInfo("ru-RU");
    static SolidColorBrush Paint(string hex,double opacity=1){
        var result=new SolidColorBrush((Color)ColorConverter.ConvertFromString(hex)){Opacity=opacity};
        result.Freeze();return result;
    }
    static readonly Brush white=Paint("#FAF9F7"),soft=Paint("#E1E0DE"),dim=Paint("#B9B8B8"),ink=Paint("#161618"),line=Paint("#FFFFFF",.11);
    Brush accent,tint,edge,choiceTint,choiceText,hotTint;
    static readonly Typeface regular=Font("Horizon Manrope500"),heavy=Font("Horizon Manrope700"),hardware=Font("Horizon Inter600");
    static Typeface Font(string family){
        var root=System.IO.Packaging.PackUriHelper.Create(new Uri("application:///",UriKind.Absolute));
        return new Typeface(new FontFamily(root,"./fonts/#"+family+", Segoe UI"),FontStyles.Normal,FontWeights.Normal,FontStretches.Normal);
    }
    void Theme(){string c=accents[prefs[3]];accent=Paint(c);tint=Paint(c,.13);edge=Paint(c,.40);choiceTint=Paint(c,.18);hotTint=Paint(c,.24);
        var rgb=((SolidColorBrush)accent).Color;
        choiceText=new SolidColorBrush(Color.FromRgb((byte)(rgb.R*.78+56),(byte)(rgb.G*.78+56),(byte)(rgb.B*.78+56)));}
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
        add("Размер шрифта","slider",Enumerable.Range(12,7).Select(i=>i+" пкс").ToArray(),"Размер подписей и значений в настройках.");
        add("Прозрачность фона","slider",Enumerable.Range(0,13).Select(i=>i*5+"%").ToArray(),"Чем выше значение, тем лучше видна игра за меню.");
        add("Цвет акцента","colors",new[]{"Оранжевый","Голубой","Сиреневый","Коралловый","Янтарный"},"Цвет активной категории, ползунков и выбранных значений.");
        add("Анимация меню","switch",new[]{"Выкл.","Вкл."},"Плавное открытие и закрытие панели.");
        add("Описания параметров","switch",new[]{"Выкл.","Вкл."},"Пояснения к выбранному пункту под списком.");
        add("Открыть и скрыть меню","bind",new[]{KeyInterop.KeyFromVirtualKey(hotKey).ToString()},"Выбери клавишу. Esc отменяет назначение. На геймпаде нажми View + Menu или LB + Menu.");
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
            case "FIND":openIndex=-1;FocusSearch(true);break;
            case "SHOW":deviceFocus=groupPick=-1;openIndex=-1;searchFocus=false;selectQuery=false;waiting="";confirm=false;serviceConfirm=false;notice="";dialog=0;busy=false;break;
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
                ArrangeScreen();SyncDevices();
                if(firstSnapshot)cursor[2]=Math.Max(0,pages[2].FindIndex(r=>r.Key=="frame_generation"));
                Interface();waiting="";RefreshSearch(false);AdjustScroll();
                if(Picking&&(Current==null||Current.Kind!="choice"||openIndex>=Current.Values.Length))openIndex=-1;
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
        groupPick=deviceFocus=openIndex=-1;EndSearch();page=(section+9)%9;confirm=false;serviceConfirm=false;notice="";AdjustScroll();InvalidateVisual();
    }
    internal void Wheel(int amount){
        HoverChoice(null,-1);
        if(drag)return;
        if(groupPick>=0){GroupStep(-Math.Sign(amount));return;}
        deviceFocus=-1;
        if(Picking){Pick(-Math.Sign(amount));return;}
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
        if(i==r.At||r.Id.StartsWith("p")&&r.Codes!=null&&r.Codes[i]==255)return;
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
        if(!confirm){confirm=true;notice=PadTab?L("Сбросить геймпад, сохранив настройки стиков? Enter — да, Esc — отмена.","Reset gamepad except stick tuning? Enter confirms, Esc cancels."):L("Сбросить раздел? Нажми ещё раз или Enter. Esc — отмена.","Reset this section? Press Enter to confirm or Esc to cancel.");InvalidateVisual();return;}
        confirm=false;notice="";
        if(page==7){prefs=(int[])defaults.Clone();Save();Send("DEFAULTKEY");}
        else Send("RESET "+(PadTab?10:page));
        InvalidateVisual();
    }
    internal void ActionKey(int action){
        HoverChoice(null,-1);
        if(waiting!=""||drag||moving)return;
        if(Picking){
            if((action&32)!=0)CloseChoice();
            else if((action&16)!=0){int i=openIndex;CloseChoice();SetIndex(i);}
            else if((action&15)!=0)Pick((action&5)!=0?-1:1);
            return;
        }
        if(dialog!=0){PresetAction(action);return;}
        if(serviceConfirm){ServiceKey(action);return;}
        if((action&32)!=0&&(Searching||searchFocus)){EndSearch();return;}
        if(Searching&&(action&192)!=0){Go(order[(Array.IndexOf(order,returnPage)+((action&64)!=0?8:1))%9]);return;}
        if(searchFocus&&(action&31)!=0)BlurSearch();
        if(page==Service){ServiceKey(action);return;}
        if(DeviceKey(action))return;
        if(!confirm&&(action&16)!=0&&Current!=null&&Current.Kind=="choice"&&Options(Current).drop){
            openIndex=Current.At;InvalidateVisual();return;
        }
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
        if(p.X<226||p.X>804||p.Y<rowY||p.Y>=rowY+rowH*visible)return -1;
        int i=top[page]+(int)((p.Y-rowY)/rowH);return i<List.Count?i:-1;
    }
    int NavAt(Point p){
        if(p.X<8||p.X>201)return -1;
        foreach(int i in order){int y=NavY(i);if(p.Y>=y&&p.Y<y+NavH)return i;}
        return -1;
    }
    int NavH {get{return prefs[5]!=0?44:38;}}
    int NavY(int i){return i==7?height-56-NavH:74+(i==Service?7:i)*(NavH+4);}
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
        if(groupPick>=0){GroupPointer(p,false,false);Cursor=Cursors.Hand;return;}
        if(dialog==0&&DeviceHit(p)>=0){Cursor=Cursors.Hand;return;}
        if(deviceFocus>=0&&RowAt(p)>=0){deviceFocus=-1;InvalidateVisual();}
        if(Picking){SelectChoice(p,false);Cursor=Cursors.Hand;return;}
        if(SearchAt(p)&&dialog==0&&!serviceConfirm){Cursor=Cursors.IBeam;return;}
        if(CanMove(p)){HoverChoice(null,-1);Cursor=Cursors.SizeAll;return;}
        if(serviceConfirm||page==Service&&(scanButton.Contains(p)||cleanButton.Contains(p))){Cursor=Cursors.Hand;return;}
        if(dialog!=0||InHeader(p)||LanguageAt(p)){HoverChoice(null,-1);Cursor=Cursors.Hand;return;}
        int idx=RowAt(p);Cursor=idx>=0||NavAt(p)>=0||p.X>650&&p.Y>height-44||CloseAt(p)?Cursors.Hand:Cursors.Arrow;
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
        if(groupPick>=0){GroupPointer(p,true,button!=MouseButton.Left);return;}
        if(Picking){if(button==MouseButton.Left)SelectChoice(p,true);else CloseChoice();return;}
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
            if(Searching&&p.X>=642)EndSearch();else FocusSearch(false);
            return;
        }
        BlurSearch();
        if(LanguageAt(p)&&!busy){HoverChoice(null,-1);SetMenuLanguage(p.X>=724);return;}
        if(dialog!=0){PresetClick(p,button==MouseButton.Right);return;}
        deviceFocus=-1;
        if(DeviceHit(p)>=0&&button==MouseButton.Left){DevicePress(DeviceHit(p));return;}
        if(InHeader(p)){OpenPresets();return;}
        if(CloseAt(p)){Send("CLOSE");return;}
        if(button==MouseButton.Left&&CanMove(p)){
            if(embedded||CaptureMouse())BeginMove(screenX,screenY);
            return;
        }
        if(!Searching&&page!=Service&&p.Y>height-44&&p.X>650){ResetSection();return;}
        if(button==MouseButton.Right){ActionKey(32);return;}
        int category=NavAt(p);if(category>=0){Go(category);return;}
        if(page==Service){if(button==MouseButton.Left)ServiceClick(p);return;}
        int idx=RowAt(p);if(idx<0)return;
        cursor[page]=idx;confirm=false;notice="";var r=Current;
        if(HdrLocked(r)||r.Kind=="fixed"){InvalidateVisual();return;}
        if(r.Kind=="choice"){
            if(Options(r).drop){if(p.X>=Options(r).Left)openIndex=r.At;InvalidateVisual();return;}
            int choice=ValueAt(r,p);
            HoverChoice(r,choice);
            if(choice>=0)SetIndex(choice);
            InvalidateVisual();return;
        }
        double local=p.X-AddedWidth;
        if(r.Kind=="slider"&&p.X>=TrackLeft-10){
            dragIndex=idx;drag=embedded||CaptureMouse();
            if(r.Key=="ui0"&&drag)ScaleStart(screenX,p.X);else DragSlider(p.X);
        }
        else if(r.Kind=="display"&&p.X>=484){SetIndex(p.X<582?1:p.X<669?2:3);}
        else if(r.Kind=="colors"&&local>=664)SetIndex(Math.Max(0,Math.Min(4,(int)((local-664)/35))));
        else if(r.Kind=="steps"&&p.X>=600){int n=r.Values.Length-1;SetIndex(Math.Min(n,1+(int)((p.X-600)*n/194)));}
        else Change(local>=609&&local<706?-1:1);
        InvalidateVisual();
    }
    static void Box(DrawingContext dc,double x,double y,double w,double h,Brush fill,double radius=0,Brush stroke=null){
        dc.DrawRoundedRectangle(fill,stroke==null?null:new Pen(stroke,1),new Rect(x,y,w,h),radius,radius);
    }
    static void Text(DrawingContext dc,string text,double x,double y,double width,double height,double font,Brush color,bool bold=false,TextAlignment align=TextAlignment.Left,bool wrap=false,string face="Segoe UI"){
        if(String.IsNullOrEmpty(text))return;
        var t=new FormattedText(text,Culture,FlowDirection.LeftToRight,face=="Inter"?hardware:bold?heavy:regular,font,color,1.0);
        t.MaxTextWidth=width;if(wrap)t.MaxTextHeight=height;t.MaxLineCount=wrap?3:1;t.Trimming=TextTrimming.CharacterEllipsis;t.TextAlignment=align;
        dc.DrawText(t,new Point(x,y+Math.Max(0,(height-t.Height)/2)));
    }
    void Symbol(DrawingContext dc,int n,double x,double y,double sz,Brush brush){
        dc.PushTransform(new TranslateTransform(x,y));dc.PushTransform(new ScaleTransform(sz/24,sz/24));
        var pen=new Pen(brush,1.85){StartLineCap=PenLineCap.Round,EndLineCap=PenLineCap.Round,LineJoin=PenLineJoin.Round};
        foreach(var g in icons[n])dc.DrawGeometry(null,pen,g);dc.Pop();dc.Pop();
    }
    void HelpText(DrawingContext dc,string title,string content){
        if(!english&&Current.Key=="texture_detail"&&!content.Contains("недоступна"))
            content="Если не хватает видеопамяти, снизь детализацию на один или два уровня. Проверить расход видеопамяти можно в подробной панели F9.";
        Text(dc,title,266,540,528,20,14,white,true);
        var hint=new FormattedText(content??"",Culture,FlowDirection.LeftToRight,regular,13,dim,1);
        hint.MaxTextWidth=528;hint.MaxLineCount=3;hint.LineHeight=16;
        hint.Trimming=TextTrimming.CharacterEllipsis;
        dc.DrawText(hint,new Point(266,560));
    }
    internal int LabelWidth(Setting r){
        int left=585;
        switch(r.Kind){
            case "choice":left=Options(r).Left;break;
            case "display":left=484;break;
            case "steps":left=600;break;
            case "slider":left=TrackLeft-7;break;
            case "switch":left=r.Key=="neural_rendering"?550:658;break;
            case "colors":left=614;break;
            case "service":case "bind":left=568;break;
        }
        return left-LabelX-34;
    }
    internal int LabelSize(Setting r){
        int point=size;
        while(point>12&&ChoiceBar.Measure(r.Title,point)>LabelWidth(r))point--;
        return point;
    }
    void RenderRow(DrawingContext dc,Setting r,double y,bool focus){
        if(focus)Box(dc,226,y,RowWidth,rowH,Paint("#FFFFFF",.065),10);
        else if(y>rowY&&Current!=null&&y!=rowY+(cursor[page]-top[page]+1)*rowH)Box(dc,236,y,558,1,Paint("#FFFFFF",.065));
        int fs=LabelSize(r);
        if(Searching)DrawResultName(dc,r,y,focus);
        else Text(dc,r.Title,LabelX,y,LabelWidth(r),42,fs,focus?white:soft,focus);
        if(Marked(r))dc.DrawEllipse(accent,null,new Point(LabelX+Math.Min(LabelWidth(r),ChoiceBar.Measure(r.Title,fs))+9,y+(Searching?17:21)),2.5,2.5);
        if(Searching)y+=7;
        if(r.Kind=="choice"){DrawChoices(dc,r,y,focus);return;}
        var val=r.Value;
        if(r.Kind=="display"){
            var labels=english?new[]{"Borderless","Windowed","Fullscreen"}:new[]{"Без рамки","Оконный","Полный экран"};
            int[] edges={484,582,669,794};
            for(int i=0;i<3;i++)Pill(dc,labels[i],edges[i],y,edges[i+1]-edges[i],14,Math.Max(1,r.At)==i+1,false);
        }else if(r.Kind=="switch"){
            bool on=IsOn(r);Box(dc,760,y+11,34,20,on?accent:Paint("#FFFFFF",.23),10);
            dc.DrawEllipse(on?ink:white,null,new Point(on?784:770,y+21),7,7);
            if(r.Key=="neural_rendering")Text(dc,NeuralState(),550,y,198,42,12,nrStatus.StartsWith("Active at ")?accent:dim,false,TextAlignment.Right);
            else if(r.Id.StartsWith("x"))Text(dc,L("Перезапуск","Restart"),658,y,90,42,12,dim,false,TextAlignment.Right);
        }else if(r.Kind=="steps"){
            int n=r.Values.Length-1;
            for(int i=1;i<=n;i++){
                double w=194.0/n,x=600+(i-1)*w;
                Pill(dc,r.Values[i],x,y,w,14,Math.Max(1,r.At)==i,false);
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
            Box(dc,TrackLeft,y+19,145,4,Paint("#FFFFFF",.2),2);
            Box(dc,TrackLeft,y+19,145*f,4,accent,2);
            dc.DrawEllipse(white,null,new Point(TrackLeft+145*f,y+21),7,7);
            if(val.StartsWith("Авто (")||val.StartsWith("Auto ("))val=val.Substring(6).TrimEnd(')');
            Text(dc,val,721,y,73,42,14,white,true,TextAlignment.Right);
        }else if(r.Kind=="colors"){
            for(int i=0;i<5;i++){
                var c=Paint(accents[i]);var p=new Point(631+i*35,y+21);
                dc.DrawEllipse(c,null,p,11,11);
                if(i==r.At){dc.DrawEllipse(null,new Pen(c,2),p,14,14);Symbol(dc,14,p.X-8,p.Y-8,16,ink);}
            }
        }else if(r.Kind=="bind"||r.Kind=="service"){
            var label=waiting==r.Id?L("Нажми клавишу…","Press a key…"):val;
            double w=Math.Max(48,Math.Min(226,ChoiceBar.Measure(label,14)+22));
            Box(dc,794-w,y+7,w,28,Paint("#FFFFFF",.08),8,waiting==r.Id?accent:line);
            Text(dc,label,794-w,y,w,42,14,white,true,TextAlignment.Center);
        }else{
            if(r.Kind=="fixed")Symbol(dc,15,778,y+13,16,dim);
            if(val=="Авто (DLSS или FSR)")val="Авто";
            Text(dc,val,585,y,185,42,14,focus?accent:white,true,TextAlignment.Right,true);
        }
    }
    protected override void OnRender(DrawingContext dc) {
        base.OnRender(dc);
        DrawFrame(dc);
    }
    internal void DrawFrame(DrawingContext dc) {
        int h=height;
        dc.PushClip(new RectangleGeometry(new Rect(0,0,PanelWidth,h),16,16));
        Box(dc,0,0,PanelWidth,h,Paint("#111316",1-prefs[2]*.05),16);
        Box(dc,0,0,PanelWidth,64,Paint("#000000",.26));
        Box(dc,0,64,210,h-108,Paint("#000000",.22));Box(dc,209,64,1,h-108,line);
        Box(dc,0,63,PanelWidth,1,line);Box(dc,0,h-44,PanelWidth,44,Paint("#000000",.24));Box(dc,0,h-44,PanelWidth,1,line);
        DrawHeader(dc);
        DrawHardware(dc);
        foreach(int i in order){
            int y=NavY(i);if(i==page)Box(dc,8,y,193,NavH,tint,10);
            Symbol(dc,i,20,y+(NavH-18)/2,18,i==page?accent:dim);
            Text(dc,i==Service?L("Обслуживание","Maintenance"):L(nav[i],enNav[i]),51,y,146,NavH,15,i==page?accent:soft,i==page);
        }
        if(page==Service)DrawService(dc);
        else {
        if(Searching)DrawResultsTitle(dc);
        else if(DeviceBar)DrawDeviceBar(dc);
        else Text(dc,L(Titles[page],enTitles[page]),236,64,450,52,20,white,true);
        if(!DeviceBar&&!Searching&&List.Count>0)Text(dc,(cursor[page]+1)+" / "+List.Count,698,64,96,52,13,dim,true,TextAlignment.Right);
        for(int i=0;i<visible && top[page]+i<List.Count;i++){
            var item=List[top[page]+i];
            bool locked=HdrLocked(item);
            if(locked)dc.PushOpacity(.48);
            if(item.Key=="pc_memory")DrawBudget(dc,rowY+i*rowH,cursor[page]==i+top[page]);
            else RenderRow(dc,item,rowY+i*rowH,cursor[page]==i+top[page]);
            if(locked)dc.Pop();
        }
        if(List.Count>visible){
            double length=rowH*visible;
            Box(dc,811,rowY,3,length,line,2);Box(dc,811,rowY+length*top[page]/List.Count,3,length*visible/List.Count,accent,2);
        }
        if(prefs[5]!=0&&Current!=null){
            Box(dc,226,536,578,1,line);Symbol(dc,9,236,546,17,accent);
            if(Current.Key=="pc_memory")HelpText(dc,Current.Title,Advisor.Read(diagnosis,english).Tip);
            else if(Current.Key=="frame_generation"||Current.Key=="frame_generator")DrawGenerationHelp(dc,Current);
            else if(Current.Kind=="choice")ChoiceHelp(dc,Current,13);
            else HelpText(dc,Current.Title,IsNeural(Current)?NeuralHelp(Current):Current.Help);
        }
        }
        string message=waiting!=""?L("Нажми клавишу. Esc — отменить.","Press a key. Esc to cancel."):notice;
        if(message!="")Text(dc,message,16,h-44,621,44,13,accent,true,TextAlignment.Left,true);
        else {
            double x=16;
            foreach(var pair in new[]{new[]{gamepad?"LB / RB":"Tab",L("Раздел","Section")},new[]{"↑  ↓",L("Выбор","Select")},new[]{"←  →",L("Изменить","Change")},new[]{gamepad?"B":"Esc",Searching?L("Очистить поиск","Clear search"):L("Закрыть","Close")}}){
                double w=ChoiceBar.Measure(pair[0],12)+14;Box(dc,x,h-32,w,20,Paint("#FFFFFF",.04),4,line);
                Text(dc,pair[0],x,h-44,w,44,12,white,true,TextAlignment.Center);x+=w+8;
                double length=ChoiceBar.Measure(pair[1],12)+4;
                Text(dc,pair[1],x,h-44,length,44,12,dim);x+=length+12;
            }
        }
        if(Searching)Text(dc,L("Ctrl+F   Поиск","Ctrl+F   Search"),650,h-44,154,44,12,dim,false,TextAlignment.Right);
        else if(page!=Service){
            Symbol(dc,10,657,h-29,14,dim);Text(dc,confirm?L("Подтвердить","Confirm"):PadTab?L("Сбросить геймпад","Reset gamepad"):L("Сбросить раздел","Reset section"),677,h-44,130,44,12,dim);
        }
        DrawGroups(dc);DrawChoiceList(dc);
        DrawPresets(dc);
        if(serviceConfirm)DrawServiceConfirm(dc);
        dc.Pop();Box(dc,1,1,PanelWidth-2,h-2,null,16,Paint("#FFFFFF",.18));
    }
}
