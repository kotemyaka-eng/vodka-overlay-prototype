using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows;
using System.Windows.Media;

internal sealed partial class SettingsPanel {
    // All settings stay in pages[5] so that a search can edit a different group.
    // The visible list contains the same Setting instances, not copies.
    readonly List<Setting> deviceRows=new List<Setting>();
    static readonly string[] padRu={"Пешком","Авто и мото","Лодка","Авиация","Дрон","Общие кнопки","Стики и вибрация","Подсветка","Динамик","Сенсор","DualSense Edge"};
    static readonly string[] padEn={"On foot","Driving","Boat","Aircraft","Drone","Shared buttons","Sticks & haptics","Light bar","Speaker","Touchpad","DualSense Edge"};
    internal bool hasDevices;
    internal int device=-1;
    int deviceFocus=-1,groupPick=-1,lastGroup;
    const int GroupRowH=34,GroupTop=116;
    bool DeviceBar {get{return page==5&&hasDevices;}}
    bool PadTab {get{return DeviceBar&&device>=0;}}
    string GroupTitle(int i){return L(padRu[i],padEn[i]);}
    static int PadGroup(Setting r){
        if(r.Page!=5)return -1;
        string k=r.Key;
        if(k.StartsWith("pad_")){
            switch(k.Split('_')[1]){
                case "foot":return 0;
                case "drive":return 1;
                case "boat":return 2;
                case "fly":return 3;
                case "drone":return 4;
                case "shared":return 5;
            }
        }
        if(k.StartsWith("left_stick_")||k.StartsWith("right_stick_"))return 6;
        if(!k.StartsWith("controller_"))return -1;
        k=k.Substring(11);
        if(k.StartsWith("edge_"))return 10;
        if(k.StartsWith("touchpad")||k.StartsWith("swipe_"))return 9;
        if(k.StartsWith("light_bar")||k=="wanted_stars")return 7;
        if(k.StartsWith("speaker")||k=="cop_scanner"||k=="mute_button")return 8;
        return 6;
    }
    void RefillDeviceRows(){
        deviceRows.Clear();
        foreach(var r in pages[5])if(PadGroup(r)==device)deviceRows.Add(r);
    }
    void SyncDevices(){
        bool was=hasDevices;
        hasDevices=pages[5].Any(r=>r.Key.StartsWith("pad_"));
        if(!hasDevices){device=-1;groupPick=deviceFocus=-1;return;}
        if(!was&&pages[5].Any(r=>r.Id=="c0"&&r.Kind=="fixed"))device=0;
        RefillDeviceRows();
        if(deviceRows.Count==0){device=-1;RefillDeviceRows();}
        cursor[5]=Math.Min(cursor[5],Math.Max(0,deviceRows.Count-1));
        top[5]=Math.Min(top[5],cursor[5]);
    }
    void SwitchDevice(int n){
        if(!DeviceBar||n< -1||n>=padRu.Length)return;
        if(n>=0)lastGroup=n;
        if(device!=n){cursor[5]=top[5]=0;}
        device=n;groupPick=deviceFocus=openIndex=-1;
        confirm=false;notice="";HoverChoice(null,-1);
        RefillDeviceRows();AdjustScroll();InvalidateVisual();
    }
    int TabsX {get{return PadTab?368:444;}}
    int DeviceHit(Point p){
        if(!DeviceBar||p.Y<72||p.Y>=108)return -1;
        if(p.X>=TabsX&&p.X<TabsX+194)return p.X<TabsX+108?0:1;
        return PadTab&&p.X>=570&&p.X<728?2:-1;
    }
    void DevicePress(int tab){
        if(tab==2){
            groupPick=device;deviceFocus=-1;confirm=false;notice="";
            InvalidateVisual();
        }else SwitchDevice(tab==0?-1:lastGroup);
    }
    void GroupPointer(Point p,bool click,bool cancel){
        int i=(int)Math.Floor((p.Y-GroupTop)/GroupRowH);
        bool hit=!cancel&&p.X>=570&&p.X<784&&i>=0&&i<padRu.Length;
        if(click){
            if(hit)SwitchDevice(i);
            else {groupPick=-1;InvalidateVisual();}
        }else if(hit&&groupPick!=i){groupPick=i;InvalidateVisual();}
    }
    void GroupStep(int delta){
        groupPick=(groupPick+delta+padRu.Length)%padRu.Length;InvalidateVisual();
    }
    bool DeviceKey(int action){
        if(!DeviceBar)return false;
        if(groupPick>=0){
            if((action&32)!=0){groupPick=-1;InvalidateVisual();}
            else if((action&16)!=0)SwitchDevice(groupPick);
            else if((action&15)!=0)GroupStep((action&5)!=0?-1:1);
            return true;
        }
        if(deviceFocus<0){
            if((action&1)==0||cursor[5]!=0)return false;
            deviceFocus=PadTab?1:0;confirm=false;notice="";
        }else if((action&192)!=0){deviceFocus=-1;return false;}
        else if((action&1)!=0){deviceFocus=-1;OpenPresets();}
        else if((action&34)!=0)deviceFocus=-1;
        else if((action&16)!=0)DevicePress(deviceFocus);
        else if((action&12)!=0){
            int n=PadTab?3:2;
            deviceFocus=(deviceFocus+n+((action&4)!=0?-1:1))%n;
        }
        InvalidateVisual();return true;
    }
    void DrawDeviceBar(DrawingContext dc){
        Text(dc,L("Управление","Controls"),236,64,130,52,20,white,true);
        int x=TabsX;
        Box(dc,x,72,194,36,Paint("#FFFFFF",.055),10);
        for(int i=0;i<2;i++){
            int left=x+(i==0?3:108),w=i==0?104:83;
            bool active=(i==1)==PadTab;
            Box(dc,left,75,w,30,active?choiceTint:null,8,deviceFocus==i?white:null);
            Text(dc,i==0?L("Клавиатура","Keyboard"):L("Геймпад","Gamepad"),left,75,w,30,14,active?choiceText:dim,true,TextAlignment.Center);
        }
        if(PadTab){
            Box(dc,570,72,158,36,Paint("#FFFFFF",.07),10,deviceFocus==2?white:null);
            Text(dc,GroupTitle(device),580,72,122,36,device==6?12:14,white,true);
            Symbol(dc,19,703,83,14,accent);
        }
        Text(dc,(cursor[5]+1)+" / "+List.Count,732,64,62,52,12,dim,true,TextAlignment.Right);
    }
    void DrawGroups(DrawingContext dc){
        if(groupPick<0||!PadTab)return;
        Box(dc,570,GroupTop-4,214,padRu.Length*GroupRowH+8,ink,12,line);
        for(int i=0;i<padRu.Length;i++){
            int y=GroupTop+i*GroupRowH;
            if(groupPick==i)Box(dc,576,y,202,GroupRowH-1,tint,8);
            Text(dc,GroupTitle(i),588,y,180,GroupRowH,14,device==i?accent:white,true);
        }
    }
}
