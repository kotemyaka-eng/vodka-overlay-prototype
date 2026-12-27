using System;
using System.Linq;
using System.Text;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Media;

internal sealed partial class SettingsPanel {
    // 0 closed, 1 list, 2 new name, 3 overwrite, 4 load, 5 delete, 6 compare.
    internal int dialog;
    internal string[] names=new string[0];
    internal string selected="",draft="",target="",error="";
    internal bool busy,sharedProfiles;
    int pos,first;
    int count {get{return Math.Max(1,Math.Min(5,names.Length));}}
    int buttonsY {get{return dialog==1?215+count*42:229;}}
    const int PresetLeft=210,PresetWidth=238;
    internal static bool InHeader(Point p){return p.X>=PresetLeft&&p.X<PresetLeft+PresetWidth&&p.Y>=12&&p.Y<52;}
    internal void OpenPresets(bool showList=false){
        BlurSearch();if(dialog==2)Send("NAMING 0");
        if(!showList&&Modified){OpenComparison();return;}
        dialog=1;error="";confirm=false;notice="";
        pos=Array.IndexOf(names,selected);
        if(pos<0)pos=names.Length==0?1:0;
        first=Math.Max(0,pos-count+1);InvalidateVisual();
    }
    void BackPreset(){
        if(dialog==1){dialog=0;InvalidateVisual();}
        else OpenPresets(true);
    }
    void MovePreset(int step,int length){
        if(busy||length==0)return;
        pos=(Math.Min(pos,length-1)+step+length)%length;
        if(pos==names.Length && (sharedProfiles||selected==""))pos=step<0?length-3:length-1;
        if(pos<0)pos=length-1;
        if(pos<names.Length)first=Math.Max(pos-count+1,Math.Min(pos,first));
        InvalidateVisual();
    }
    internal void BeginPreset(int index){
        if(busy)return;
        if(index<names.Length){dialog=4;target=names[index];}
        else if(!sharedProfiles&&index==names.Length&&selected!="") {dialog=3;target=selected;}
        else {dialog=2;draft="";Send("NAMING 1");}
        pos=1;error="";InvalidateVisual();
    }
    internal void AcceptPreset(){
        if(busy)return;
        if(dialog==1){BeginPreset(pos);return;}
        if(dialog==2){
            target=draft.Trim();
            if(target==""||names.Any(n=>String.Equals(n,target,StringComparison.OrdinalIgnoreCase))){
                error=target==""?L("Введи название.","Enter a name."):L("Это имя уже занято.","This name is taken.");InvalidateVisual();return;
            }
        }
        busy=true;
        Send("PRESET\t"+(dialog==2?"NEW":dialog==3?"SAVE":dialog==5?"DELETE":"LOAD")+"\t"+target);
        InvalidateVisual();
    }
    void PresetAction(int key){
        if(busy)return;
        if(dialog==6){CompareKeys(key);return;}
        if((key&32)!=0){BackPreset();return;}
        if((key&16)!=0){
            if(dialog!=1&&pos==0)BackPreset();else AcceptPreset();
        }else if((key&15)!=0)MovePreset((key&5)!=0?-1:1,dialog==1?names.Length+2:2);
    }
    internal void PresetClick(Point p,bool right){
        if(busy)return;
        if(dialog==6){p.X+=79;p.Y+=16;CompareClick(p,right);return;}
        if(InHeader(p)){BackPreset();return;}
        p.X-=PresetLeft-246;
        p.Y+=9;
        if(right||p.X<246||p.X>626||p.Y<73||p.Y>buttonsY+58){BackPreset();return;}
        if(p.Y>=buttonsY&&p.Y<=buttonsY+42&&p.X>=262&&p.X<=610){
            bool left=p.X<436;
            if(dialog==1){
                if(sharedProfiles)BeginPreset(names.Length+1);
                else if(!left||selected!="")BeginPreset(names.Length+(left?0:1));
            }else if(left)BackPreset();else AcceptPreset();
        }else if(dialog==1&&p.Y>=124&&p.Y<124+count*42){
            int index=first+(int)((p.Y-124)/42);
            if(index<names.Length){
                if(p.X>=570&&p.X<=610){
                    if(sharedProfiles&&names[index]==selected)return;
                    dialog=5;target=names[index];pos=0;error="";InvalidateVisual();
                }else BeginPreset(index);
            }
        }
    }

    // The overlay never takes focus. Translate just the key presses forwarded
    // while naming, with the layout used by the game and no dead-key state change.
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hwnd,out uint pid);
    [DllImport("user32.dll")] static extern IntPtr GetKeyboardLayout(uint thread);
    [DllImport("user32.dll")] static extern short GetKeyState(int key);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern int ToUnicodeEx(uint vk,uint scan,byte[] state,StringBuilder output,int length,uint flags,IntPtr layout);
    void TypeName(int vk,bool shift){
        error="";pos=1;
        if(vk==8){if(draft.Length>0)draft=draft.Substring(0,draft.Length-1);return;}
        foreach(char c in TranslateKey(vk,shift))if(draft.Length<(sharedProfiles?40:24)&&(char.IsLetterOrDigit(c)||" _-().+".Contains(c)))draft+=c;
    }
    static string TranslateKey(int vk,bool shift){
        uint pid;
        var layout=GetKeyboardLayout(GetWindowThreadProcessId(GetForegroundWindow(),out pid));
        var state=new byte[256];state[16]=(byte)(shift?128:0);state[20]=(byte)(GetKeyState(20)&1);
        var output=new StringBuilder(8);
        return ToUnicodeEx((uint)vk,0,state,output,8,4,layout)>0?output.ToString():"";
    }
    void DrawPresets(DrawingContext dc){
        if(dialog==0)return;
        Box(dc,0,64,PanelWidth,height-64,Paint("#000000",.36));
        if(dialog==6){dc.PushTransform(new TranslateTransform(-79,-16));DrawComparison(dc);dc.Pop();return;}
        dc.PushTransform(new TranslateTransform(PresetLeft-246,-9));
        Box(dc,246,73,380,buttonsY+58-73,ink,12,line);
        string title=dialog==1?(sharedProfiles?L("Общие профили","Shared profiles"):L("Мои пресеты","My presets")):dialog==2?L("Новый пресет","New preset"):
            (dialog==3?L("Обновить «","Update “"):dialog==5?L("Удалить пресет «","Delete preset “"):L("Применить «","Apply “"))+target+L("»?","”?");
        Text(dc,title,262,79,348,dialog==5?62:42,18,white,true,TextAlignment.Left,true);
        if(dialog==1){
            if(names.Length==0)Text(dc,L("Сохранённых пресетов пока нет","No saved presets yet"),274,124,320,42,15,dim);
            for(int i=first;i<Math.Min(names.Length,first+count);i++){
                int y=124+42*(i-first);
                bool active=selected==names[i];
                if(active||pos==i)Box(dc,262,y,348,42,active?tint:Paint("#FFFFFF",.06),6,pos==i&& !active?edge:null);
                Text(dc,names[i],274,y,261,42,16,active?accent:white,active);
                if(active)Symbol(dc,14,541,y+12,18,accent);
                if(!sharedProfiles||!active)Symbol(dc,18,581,y+12,17,dim);
            }
            if(names.Length>count)Box(dc,614,124+first*42.0*count/names.Length,3,42.0*count*count/names.Length,accent,2);
            Text(dc,sharedProfiles?L("Изменения сохраняются автоматически в F10 и лаунчере VODKA.","Changes are saved automatically in F10 and the VODKA launcher."):L("Сохраняются настройки игры и управления. Оформление меню остаётся общим.","Presets save game settings and controls. Menu appearance stays the same."),262,buttonsY-78,345,59,14,dim,false,TextAlignment.Left,true);
        }else{
            if(dialog==2){
                Box(dc,262,123,348,44,Paint("#FFFFFF",.07),6,accent);
                Text(dc,draft==""?L("Название пресета","Preset name"):draft+"│",274,123,323,44,16,draft==""?dim:white,true);
            }
            string hint=dialog==2?(sharedProfiles?L("Название общего профиля до 40 символов.","Shared profile name, up to 40 characters."):L("Введи название до 24 символов.","Enter a name of up to 24 characters.")):
                dialog==3?L("Текущие настройки заменят сохранённые в этом пресете.","Your current settings will replace those stored in this preset."):
                dialog==5?L("Настройки в игре останутся прежними. Восстановить пресет после удаления нельзя.","Your current settings will stay the same. You can’t undo this deletion."):
                L("Текущие настройки игры и управления будут заменены. Некоторые изменения требуют перезапуска.","This will replace your game settings and controls. Some changes require a restart.");
            Text(dc,busy?L("Подожди…","Please wait…"):error==""?hint:error,262,dialog==2?171:140,346,dialog==2?47:76,14,error==""?dim:accent,false,TextAlignment.Left,true);
        }
        int yb=buttonsY;
        bool left=pos==(dialog==1?names.Length:0);
        Box(dc,262,yb-12,348,1,line);
        if(sharedProfiles&&dialog==1){
            Box(dc,262,yb,348,42,accent,6);
            Text(dc,L("Сохранить как…","Save as…"),262,yb,348,42,15,ink,true,TextAlignment.Center);
            dc.Pop();return;
        }
        Box(dc,262,yb,170,42,left?tint:null,6,left?accent:line);
        Box(dc,440,yb,170,42,dialog==5?Paint("#FF9075"):accent,6);
        Text(dc,dialog==1?L("Сохранить","Save"):L("Отмена","Cancel"),262,yb,170,42,15,dialog==1&&selected==""?dim:white,true,TextAlignment.Center);
        Text(dc,dialog==1?L("Сохранить как…","Save as…"):dialog==4?L("Применить","Apply"):dialog==5?L("Удалить","Delete"):L("Сохранить","Save"),440,yb,170,42,15,ink,true,TextAlignment.Center);
        dc.Pop();
    }
}
