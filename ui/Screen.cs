using System;
using System.Linq;
using System.Globalization;
using System.Windows;
using System.Windows.Media;

internal sealed partial class SettingsPanel {
    string usage="-/-",diagnosis="measure";
    internal bool HdrLocked(Setting r){
        if(!r.Key.StartsWith("hdr_")||r.Kind!="slider")return false;
        var hdr=pages[0].FirstOrDefault(t=>t.Key=="hdr");
        return hdr==null||!IsOn(hdr);
    }
    void ArrangeScreen(){
        var rows=pages[0];
        if(!rows.Any(r=>r.Key=="perf_alerts"))return;
        foreach(string key in new[]{"perf_alerts","pc_memory","hdr","hdr_peak_brightness","hdr_black_level","hdr_brightness","hdr_paper_white"}){
            if(key=="pc_memory"){
                rows.Add(new Setting{Page=0,Key=key,Id="memory",Title="VRAM",Kind="fixed",Help="",Values=new[]{"—"},Codes=new[]{0}});
                continue;
            }
            var item=rows.FirstOrDefault(r=>r.Key==key);
            if(item!=null){rows.Remove(item);rows.Add(item);}
        }
    }
    void DrawBudget(DrawingContext dc,int y,bool focus){
        if(focus)Box(dc,265,y,581+AddedWidth,50,tint,6,edge);
        else Box(dc,277,y+50,559+AddedWidth,1,line);
        var a=Advisor.Read(diagnosis,english);
        string[] pair=usage.Split('/');
        double used=0,total=0;
        bool valid=pair.Length==2&&double.TryParse(pair[0],NumberStyles.Float,CultureInfo.InvariantCulture,out used)
            &&double.TryParse(pair[1],NumberStyles.Float,CultureInfo.InvariantCulture,out total)
            &&total>0&&used>=0&&!Double.IsInfinity(total)&&!Double.IsInfinity(used);
        string amount=valid?english?usage.Replace("/"," of ")+" GB":usage.Replace('.',',').Replace("/"," из ")+" ГБ":"—";
        Brush color=a.Pressure?Paint("#FF9075",1):accent;
        Text(dc,L("Видеопамять","Video memory"),277,y+2,470,23,16,white,true);
        var hint=a.Title+" · "+a.Tip;
        Text(dc,hint,277,y+25,480,22,13,soft);
        Text(dc,amount,770,y+1,240,26,16,white,true,TextAlignment.Right,false,"Bahnschrift");
        Box(dc,770,y+34,240,5,line,3);
        if(valid&&used>0)Box(dc,770,y+34,240*Math.Min(1,used/total),5,color,3);
    }
}
