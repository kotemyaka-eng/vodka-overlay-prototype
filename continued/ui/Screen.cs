using System;
using System.Linq;
using System.Globalization;
using System.Windows;
using System.Windows.Media;

internal sealed partial class SettingsPanel {
    string[] frameStatus;
    internal string GenerationLine(){
        var v=frameStatus;
        if(v==null)return L("Ожидание данных…","Waiting for data…");
        return L("Сейчас: ","Now: ")+(v[1]==""?L("Выкл.","Off"):v[1])
            +L("     Доступны: ","     Ready: ")+(v[2]==""?L("нет","none"):v[2])
            +L("     Авто: ","     Auto: ")+(v[3]==""?"—":v[3]);
    }
    internal string GenerationTip(Setting r){
        if(frameStatus!=null){
            int pos=(r.Key=="frame_generation"?4:6)+(english?1:0);
            if(frameStatus[pos]!="")return frameStatus[pos];
        }
        return r.Key=="frame_generation"?L("Отклик управления зависит от частоты кадров до генерации.","Input response depends on the frame rate before generation."):
            L("Авто выбирает доступный генератор. Переход на XeSS и обратно требует перезапуска.","Auto picks an available generator. Switching to or from XeSS requires a restart.");
    }
    void DrawGenerationHelp(DrawingContext dc,Setting r){
        Text(dc,GenerationLine(),266,540,528,24,14,accent,true);
        Text(dc,GenerationTip(r),266,564,528,44,13,soft,false,TextAlignment.Left,true);
    }
    string usage="-/-",diagnosis="measure";
    internal bool HdrLocked(Setting r){
        if(!r.Key.StartsWith("hdr_")||r.Kind!="slider")return false;
        var hdr=pages[0].FirstOrDefault(t=>t.Key=="hdr");
        return hdr==null||!IsOn(hdr);
    }
    void OrderRows(int section, params string[] keys){
        var rows=pages[section];
        var first=keys.Select(k=>rows.FirstOrDefault(r=>r.Key==k)).Where(r=>r!=null).ToList();
        rows.RemoveAll(first.Contains);
        rows.InsertRange(0,first);
    }
    void ArrangeScreen(){
        if(pages[0].Any(r=>r.Key=="panel_key")){
            OrderRows(0,"resolution","display_mode","frame_rate","frame_pacing","gamma","sync_interval","desired_fps","perf_overlay","panel_key","panel_scale");
            OrderRows(1,"texture_detail","texture_sharpness","anisotropic_filtering","color_filter","depth_of_field","first_person","first_person_key");
            OrderRows(2,"upscaler","upscaler_mode","upscaler_sharpening","upscaler_sharpener","ray_reconstruction","raw_reflections",
                "neural_rendering","neural_rendering_scale","frame_generation","frame_generator","reflex","anti_lag");
            OrderRows(3,"full_reflections","shadow_smoothing");
            OrderRows(5,"control0","control1","control2","control3","control4","control54","control5","control6","control52","control53");
        }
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
        if(focus)Box(dc,226,y,578,42,Paint("#FFFFFF",.065),10);
        else Box(dc,236,y+41,558,1,line);
        var a=Advisor.Read(diagnosis,english);
        string[] pair=usage.Split('/');
        double used=0,total=0;
        bool valid=pair.Length==2&&double.TryParse(pair[0],NumberStyles.Float,CultureInfo.InvariantCulture,out used)
            &&double.TryParse(pair[1],NumberStyles.Float,CultureInfo.InvariantCulture,out total)
            &&total>0&&used>=0&&!Double.IsInfinity(total)&&!Double.IsInfinity(used);
        string amount=valid?english?usage.Replace("/"," of ")+" GB":usage.Replace('.',',').Replace("/"," из ")+" ГБ":"—";
        Brush color=a.Pressure?Paint("#FF9075",1):accent;
        Text(dc,L("Видеопамять","Video memory"),236,y,353,20,15,white,true);
        var hint=a.Title+" · "+a.Tip;
        Text(dc,hint,236,y+20,353,20,12,soft);
        Text(dc,amount,594,y,200,22,14,white,true,TextAlignment.Right,false,"Bahnschrift");
        Box(dc,594,y+28,200,5,line,3);
        if(valid&&used>0)Box(dc,594,y+28,200*Math.Min(1,used/total),5,color,3);
    }
}
