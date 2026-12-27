using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows;
using System.Windows.Input;
using System.Windows.Media;

internal sealed partial class SettingsPanel {
    sealed class Difference {
        internal string id,row,key,current,saved;
        internal int from,to;
        internal bool picked;
    }
    readonly List<Difference> changes=new List<Difference>();
    string stamp="",compared="";
    int focusDiff=-1,offsetDiff;
    bool Modified {get{return !sharedProfiles&&changes.Count>0 && selected!="" && selected==compared;}}
    int VisibleDiff {get{return Math.Min(height<600?5:6,changes.Count);}}
    int DiffBottom {get{return 170+VisibleDiff*50;}}
    bool Marked(Setting item){
        return Modified && changes.Any(d=>d.row==item.Id||d.row==item.Key);
    }
    void ResetComparison(){
        changes.Clear();compared=stamp="";
    }
    void AppendDifference(string[] f){
        int a,b;
        if(f.Length!=8||!int.TryParse(f[4],out a)||!int.TryParse(f[5],out b))return;
        changes.Add(new Difference{id=f[1],row=f[2],key=f[3],from=a,to=b,current=f[6],saved=f[7]});
    }
    void OpenComparison(){
        dialog=6;busy=false;error=notice="";confirm=false;
        focusDiff=-1;offsetDiff=0;
        foreach(var d in changes)d.picked=false;
        InvalidateVisual();
    }
    void CloseComparison(){
        dialog=0;error="";InvalidateVisual();
    }
    void MoveDifference(int delta){
        if(busy||delta==0)return;
        int n=changes.Count+4;
        focusDiff=focusDiff<0?(delta>0?0:n-1):(focusDiff+n+delta)%n;
        if(focusDiff<changes.Count)offsetDiff=Math.Min(focusDiff,Math.Max(offsetDiff,focusDiff-VisibleDiff+1));
        InvalidateVisual();
    }
    void ScrollDifference(int amount){
        if(busy||amount==0)return;
        offsetDiff=Math.Max(0,Math.Min(changes.Count-VisibleDiff,offsetDiff-Math.Sign(amount)*Math.Max(1,Math.Abs(amount)/120)));
        focusDiff=-1;InvalidateVisual();
    }
    void PickDifference(int i){
        if(busy||i<0)return;
        int n=changes.Count;
        if(i<n)changes[i].picked=!changes[i].picked;
        else if(i==n){
            bool wanted=changes.Any(d=>!d.picked);
            foreach(var d in changes)d.picked=wanted;
        }else if(i==n+1){CloseComparison();return;}
        else if(i==n+2){
            if(!Modified||!changes.Any(d=>d.picked))return;
            busy=true;error="";
            Send("PRESET\tPICK\t"+compared+"\t"+stamp+"\t"+String.Join(",",changes.Where(d=>d.picked).Select(d=>d.id)));
        }else if(i==n+3){OpenPresets(true);return;}
        InvalidateVisual();
    }
    void CompareKeys(int key){
        if((key&32)!=0){CloseComparison();return;}
        if((key&16)!=0)PickDifference(focusDiff<0?0:focusDiff);
        else if((key&15)!=0)MoveDifference((key&5)!=0?-1:1);
    }
    void CompareClick(Point p,bool right){
        int n=changes.Count,baseY=DiffBottom;
        if(right||!new Rect(254,80,622,baseY+42).Contains(p)){CloseComparison();return;}
        focusDiff=-1;
        if(new Rect(714,91,142,40).Contains(p))PickDifference(n+3);
        else if(p.X>=274&&p.X<=856&&p.Y>=170&&p.Y<baseY)PickDifference(offsetDiff+(int)(p.Y-170)/50);
        else if(new Rect(718,baseY,138,44).Contains(p))PickDifference(n);
        else if(new Rect(274,baseY+58,287,43).Contains(p))PickDifference(n+1);
        else if(new Rect(569,baseY+58,287,43).Contains(p))PickDifference(n+2);
    }
    string DiffValue(Setting item,Difference d,bool after){
        int code=after?d.to:d.from;
        string raw=after?d.saved:d.current;
        if(d.key=="menu_key"){
            int vk;if(int.TryParse(raw,out vk))return KeyInterop.KeyFromVirtualKey(vk).ToString();
        }
        if(raw=="default"){
            if(d.key=="rain_fix")return L("Как в лаунчере","Launcher");
            return L("Как в игре","Game default");
        }
        if(item!=null&&code>=0&&item.Codes!=null){
            int index=Array.IndexOf(item.Codes,code);
            if(index>=0&&index<item.Values.Length)return item.Values[index];
        }
        if(raw=="on"||raw=="off"||(code<0&&(raw=="0"||raw=="1")&&item!=null&&item.Kind=="switch"))
            return raw=="on"||raw=="1"?L("Вкл.","On"):L("Выкл.","Off");
        return raw==""?L("Авто","Auto"):raw;
    }
    void DrawComparison(DrawingContext dc){
        int yb=DiffBottom,n=changes.Count,num=changes.Count(d=>d.picked);
        Box(dc,254,80,622,yb+42,ink,12,line);
        Text(dc,L("Отличия от «","Changes from “")+compared+L("» · ","” · ")+n,274,92,435,38,20,white,true);
        Text(dc,L("Мои пресеты  ›","My presets  ›"),714,91,135,40,14,accent,true,TextAlignment.Right);
        if(focusDiff==n+3)Box(dc,714,93,142,36,null,6,accent);
        Text(dc,L("Параметр","Setting"),318,132,260,36,13,dim);
        Text(dc,L("Сейчас","Current"),579,132,118,36,13,dim,false,TextAlignment.Center);
        Text(dc,L("В пресете","Preset"),724,132,128,36,13,dim,false,TextAlignment.Center);
        for(int j=0;j<VisibleDiff;j++){
            int i=offsetDiff+j,y=170+j*50;
            var d=changes[i];
            var item=pages.SelectMany(list=>list).FirstOrDefault(t=>t.Id==d.row||t.Key==d.row);
            Box(dc,274,y,582,1,line);
            if(d.picked||focusDiff==i)Box(dc,274,y,582,50,d.picked?tint:Paint("#FFFFFF",.05),6,focusDiff==i?accent:null);
            Box(dc,286,y+16,18,18,d.picked?accent:Paint("#FFFFFF",.10),3,d.picked?accent:dim);
            if(d.picked)Symbol(dc,14,287,y+17,16,ink);
            Text(dc,item==null?d.key:item.Title,318,y,256,50,15,white,true,TextAlignment.Left,true);
            Text(dc,DiffValue(item,d,false),579,y,118,50,15,white,true,TextAlignment.Center,true);
            Text(dc,"→",698,y,26,50,16,dim,false,TextAlignment.Center);
            Text(dc,DiffValue(item,d,true),724,y,128,50,15,accent,true,TextAlignment.Center,true);
        }
        if(n>VisibleDiff)Box(dc,863,170+VisibleDiff*50.0*offsetDiff/n,3,VisibleDiff*50.0*VisibleDiff/n,accent,2);
        Box(dc,274,yb,582,1,line);
        string note=busy?L("Применяю…","Applying…"):error!=""?error:L("Изменятся только отмеченные параметры.","Only checked settings will change.");
        Text(dc,note,286,yb,420,48,14,error!=""?accent:soft,false,TextAlignment.Left,true);
        Text(dc,num==n?L("Снять выбор","Clear selection"):L("Выбрать всё","Select all"),718,yb,128,46,14,accent,true,TextAlignment.Right);
        if(focusDiff==n)Box(dc,718,yb+4,138,37,null,6,accent);
        Box(dc,274,yb+48,582,1,line);
        Box(dc,274,yb+58,287,43,null,6,focusDiff==n+1?accent:line);
        bool enabled=num>0&&!busy;
        Box(dc,569,yb+58,287,43,enabled?accent:Paint("#FFFFFF",.06),6,focusDiff==n+2?white:null);
        Text(dc,L("Оставить как есть","Keep current"),274,yb+58,287,43,15,white,true,TextAlignment.Center);
        Text(dc,L("Взять из пресета","Use preset values")+(num>0?" · "+num:""),569,yb+58,287,43,15,enabled?ink:dim,true,TextAlignment.Center);
    }
}
