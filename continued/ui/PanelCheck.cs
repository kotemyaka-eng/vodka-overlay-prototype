using System;
using System.IO;
using System.Linq;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Collections.Generic;

class PanelCheck {
    static void Require(bool expected,string name){if(!expected)throw new Exception(name);Console.WriteLine("OK "+name);}
    static void Render(SettingsPanel p,string file){
        p.Measure(new Size(820,p.height));p.Arrange(new Rect(0,0,820,p.height));p.UpdateLayout();
        var image=new RenderTargetBitmap(820,p.height,96,96,PixelFormats.Pbgra32);
        image.Render(p);
        var encoder=new PngBitmapEncoder();encoder.Frames.Add(BitmapFrame.Create(image));
        using(var fileStream=File.Create(file))encoder.Save(fileStream);
    }
    [STAThread] static int Main(){try{RunAll();return 0;}catch(Exception e){Console.Error.WriteLine(e);return 1;}}
    static void RunAll(){
        Require(PanelWindow.LogicalButtons(2,false)==2&&PanelWindow.LogicalButtons(4,true)==2&&PanelWindow.LogicalButtons(34,true)==36,"primary mouse button in fullscreen");
        Continued();
        Check92();
        Check91();
        Check90();
        Check81();
        Check25();
        Check24();
        Check23();
        Check22();
        Check19();
        Check18();
        Check17();
        Check16();
        CheckRedraw();
        Check15();
        Check14();
        var file=Path.GetFullPath("sample/test-ui-"+Guid.NewGuid().ToString("N")+".ini");
        var p=new SettingsPanel(file);
        var commands=new List<string>();p.Send=commands.Add;p.gpu="RTX 5070 Ti";
        foreach(var line in File.ReadAllLines("sample/menu.tsv"))p.Receive(line);
        for(int i=0;i<8;i++){
            p.Go(i);Require(p.List.Count>0,p.Titles[i]+" "+p.List.Count);
            Render(p,"sample/section"+i+".png");
            if(i==6)Require(p.List.Any(r=>r.Title.Contains("Frame Warp")&&r.Kind=="fixed"),"original name retained");
        }
        p.Go(2);
        p.Receive("PRESETS\tКрасиво\tКрасиво\tБольше FPS\tНочная поездка");
        p.OpenPresets();Render(p,"sample/presets.png");
        p.PresetClick(new Point(512,356),false);
        Require(p.dialog==2 && commands.Last()=="NAMING 1","create by mouse");
        p.Receive("TYPE\t49\t0");
        Require(p.draft=="1","translate key");
        p.draft="Вечер в городе";Render(p,"sample/draft.png");
        p.ActionKey(16);Require(commands.Last()=="PRESET\tNEW\tВечер в городе","save as");
        p.Receive("SAVED\tOK");
        p.OpenPresets();p.BeginPreset(3);
        Require(p.dialog==3,"overwrite confirmation");
        p.ActionKey(32);Require(p.dialog==1,"cancel overwrite");
        p.BeginPreset(3);p.ActionKey(16);
        Require(commands.Last()=="PRESET\tSAVE\tКрасиво","confirmed overwrite");
        p.Receive("SAVED\tOK");p.OpenPresets();p.BeginPreset(1);p.ActionKey(16);
        Require(commands.Last()=="PRESET\tLOAD\tБольше FPS","load selected");
        p.Receive("SAVED\tOK");p.Receive("PRESETS\t\t");p.OpenPresets();p.ActionKey(16);
        p.ActionKey(32);p.ActionKey(32);
        Require(p.dialog==0,"empty list and cancel");
        Require(p.Current.Key=="frame_generation","highlighted generation");
        p.ActionKey(8);Require(commands.Last().StartsWith("SET g9 3"),"2x to 3x");
        p.ActionKey(4);Require(commands.Last()=="SET g9 2","3x to 2x");
        p.ActionKey(128);Require(p.page==3,"category next");
        p.Go(5);p.Wheel(-120);Require(p.Current.Key=="control1","scroll");
        p.Go(7);p.SetIndex(40);Require(p.scale==115,"scale");
        p.ActionKey(2);p.SetIndex(6);
        p.ActionKey(2);p.SetIndex(9);p.ActionKey(2);p.SetIndex(2);
        p.ActionKey(2);p.SetIndex(0);Require(!p.motion,"motion");
        p.ActionKey(2);p.SetIndex(0);Require(p.height==580,"hide descriptions");
        p.ActionKey(2);p.ActionKey(16);Require(commands.Last()=="KEY","change hotkey");
        var restored=new SettingsPanel(file);Require(restored.height==580&&restored.scale==115&&!restored.motion,"load UI settings");
    }
    static void Continued(){
        var ini=Path.GetFullPath("sample/testVC-"+Guid.NewGuid().ToString("N")+".ini");
        var p=new SettingsPanel(ini){cpu="Core Ultra 7 270K Plus",gpu="GeForce RTX 5070 Ti",ram="64",vram="16"};
        var sent=new List<string>();p.Send=sent.Add;
        foreach(var line in File.ReadAllLines("sample/continued.tsv"))p.Receive(line);
        p.Receive("PRESETS\tНатив\tНатив\tУльтра");p.Receive("SYNC\t1");p.Receive("SHOW");
        foreach(bool en in new[]{false,true}){
            p.SetMenuLanguage(en);
            string locale=en?"en":"ru";
            p.Go(2);
            Render(p,"sample/continued-"+locale+".png");
            foreach(string k in new[]{"anti_lag","shadow_smoothing","control55","LARP_4K_UI_PLANE","frame_rate","first_person"}){
                string q=k=="control55"?"nitro":k=="anti_lag"?"anti lag":k=="shadow_smoothing"?"smooth lamp":k=="LARP_4K_UI_PLANE"?"4k hud":k=="frame_rate"?"25 fps":"in vehicles";
                p.SetQuery(q);
                var r=p.List.FirstOrDefault(x=>x.Key==k);
                Require(r!=null,"Continued search "+locale+" "+k);
                if(k=="frame_rate")Require(r.Values.Contains("25")&&r.Values.Contains("120"),"new 25 and 120 fps");
                if(k=="first_person")Require(r.Values.Length>=3,"first person vehicle choice");
                if(k=="anti_lag")Render(p,"sample/lag-"+locale+".png");
                if(k=="control55")Render(p,"sample/nitro-"+locale+".png");
                p.SetQuery("");
            }
        }
        if(File.Exists(ini))File.Delete(ini);
    }
    static void Check92(){
        string ini=Path.GetFullPath("sample/test92-"+Guid.NewGuid().ToString("N")+".ini");
        var p=new SettingsPanel(ini){cpu="Core Ultra 7 270K Plus",gpu="GeForce RTX 5070 Ti",ram="64",vram="16"};
        var sent=new List<string>();p.Send=sent.Add;
        var rows=File.ReadAllLines("sample/menu92.tsv");
        foreach(var line in rows)p.Receive(line);
        p.Receive("PRESETS\tНатив\tНатив\tУльтра");p.Receive("SYNC\t1");p.Receive("SHOW");
        var left=System.Windows.Input.MouseButton.Left;
        Action<int,int> click=(x,y)=>p.PointerDown(new Point(x,y),x,left,true,y);
        p.Go(5);
        Require(p.hasDevices&&p.device==-1&&p.List[5].Id=="c54","0.9.2 keyboard / keyboard gas");
        p.PointerMove(new Point(265,347),265);
        Render(p,"sample/keyboard92.png");
        sent.Clear();p.SetIndex(3);Require(sent.Contains("SET c54 3"),"700 ms gas");
        click(589,90);
        Require(p.device==0&&p.List.Count==13&&p.List[0].Id=="p0","gamepad tab and on foot");
        Render(p,"sample/pad92.png");
        click(655,90);Render(p,"sample/groups92.png");click(650,167);
        Require(p.device==1&&p.List[0].Id=="p12","driving group");
        Render(p,"sample/driving92.png");
        click(745,137);Require(p.Picking,"gamepad choice opens");
        sent.Clear();click(690,p.pickY+p.PickHeight*6+9);
        Require(sent.Contains("SET p12 6"),"select LT/L2 by pointer");
        foreach(var line in rows)p.Receive(line);
        Require(p.device==1&&p.Current.Id=="p12","gamepad selection survives snapshot");
        p.SetQuery("Плавный газ");Require(p.Current.Id=="c54","gas found while on gamepad");
        p.SetQuery("Ручной тормоз");Require(p.List.Any(r=>r.Id=="p14"),"search across gamepad groups");
        p.SetQuery("");Require(p.device==1&&p.Current.Id=="p12","clear restores previous group");
        p.ActionKey(1);p.ActionKey(8);p.ActionKey(16);p.ActionKey(2);p.ActionKey(16);
        Require(p.device==2,"arrows and enter select boat");
        sent.Clear();click(690,634);p.ActionKey(16);
        Require(sent.SequenceEqual(new[]{"RESET 10"}),"pad reset isolated from keyboard");
        int checkedRows=0;
        foreach(bool en in new[]{false,true}){
            p.SetMenuLanguage(en);
            click(410,90);Require(p.device==-1,"keyboard tab");
            if(en)Render(p,"sample/keyboard92en.png");
            click(581,90);
            int gamepadRows=0;
            for(int i=0;i<11;i++){
                click(680,90);click(670,116+i*34+14);
                Require(p.device==i&&p.List.Count>0,"group "+i+" "+(en?"EN":"RU"));
                if(i==1&&en)Render(p,"sample/driving92en.png");
                if(i==6)Render(p,en?"sample/haptics92en.png":"sample/haptics92.png");
                if(i==8)Render(p,en?"sample/speaker92en.png":"sample/speaker92.png");
                if(i==9)Render(p,en?"sample/touch92en.png":"sample/touch92.png");
                if(i==0&&en)Render(p,"sample/pad92en.png");
                foreach(var r in p.List){
                    if(SettingsPanel.ChoiceBar.Measure(r.Title,p.LabelSize(r))>p.LabelWidth(r))throw new Exception("overflow "+r.Title);
                    if(r.Kind=="choice"&&r.Values.Length>22)throw new Exception("list height "+r.Key);
                    RequireNoDuplicateKey(r);gamepadRows++;checkedRows++;
                }
            }
            Require(gamepadRows==80,"42 controller actions, 34 device settings and 4 stick controls");
        }
        Require(checkedRows==160,"gamepad label checks both locales");
        File.Delete(ini);
    }
    static void Check91(){
        string ini=Path.GetFullPath("sample/test91-"+Guid.NewGuid().ToString("N")+".ini");
        var p=new SettingsPanel(ini){cpu="Core Ultra 7 270K Plus",gpu="GeForce RTX 5070 Ti",ram="64",vram="16"};
        var sent=new List<string>();p.Send=sent.Add;
        foreach(var line in File.ReadAllLines("sample/menu91.tsv"))p.Receive(line);
        p.Receive("PRESETS\tНатив\tНатив\tУльтра");p.Receive("SYNC\t1");p.Receive("SHOW");
        Require(p.Current.Key=="frame_generation"&&p.Current.Id=="g25","0.9.1 generation position");
        int labels=0;
        foreach(bool en in new[]{false,true}){
            p.SetMenuLanguage(en);
            for(int j=0;j<=7;j++){
                p.Go(j);
                foreach(var r in p.List){
                    if(SettingsPanel.ChoiceBar.Measure(r.Title,p.LabelSize(r))>p.LabelWidth(r))
                        throw new Exception("0.9.1 label overflow "+r.Key);
                    RequireNoDuplicateKey(r);labels++;
                }
            }
            p.Go(2);
            Require(p.List.Count==19&&p.List[5].Key=="raw_reflections"&&p.List[10].Key=="reflex","Raw after RR, generation and Reflex retained");
            p.List[0].At=2;p.List[4].At=2;
            p.PointerMove(new Point(270,347),270);
            Require(p.Current.Key=="raw_reflections"&&p.Current.At==0,"Raw disabled initially");
            Render(p,en?"sample/raw91en.png":"sample/raw91.png");
            p.Go(0);
            Require(p.List[7].Key=="perf_overlay"&&p.List[8].Key=="panel_key","performance mode before shortcut");
            p.PointerMove(new Point(260,431),260);
            Render(p,en?"sample/display91en.png":"sample/display91.png");
            p.Go(1);
            Require(p.List[6].Key=="first_person_key","F7 after first person");
            p.PointerMove(new Point(260,390),260);
            Render(p,en?"sample/first91en.png":"sample/first91.png");
        }
        p.SetMenuLanguage(false);
        p.SetQuery("Raw reflections");Require(p.Current.Key=="raw_reflections","bilingual raw search");
        sent.Clear();p.ActionKey(16);Require(sent.Contains("SET g14 2"),"Raw toggle uses correct code");
        p.SetQuery("Клавиша вида от первого лица");sent.Clear();p.SetIndex(1);
        Require(sent.Contains("SET g54 2"),"free F7");
        p.SetQuery("Режим панели FPS");sent.Clear();p.SetIndex(1);p.SetIndex(2);p.SetIndex(0);
        Require(sent.SequenceEqual(new[]{"SET g55 2","SET g55 3","SET g55 1"}),"Simple, Full and Off use 0.9.1 codes");
        Require(labels>=440,"0.9.1 bilingual labels "+labels);
        if(File.Exists(ini))File.Delete(ini);
    }
    static void RequireNoDuplicateKey(Setting r){
        if(r.Key=="menu_key")throw new Exception("Duplicate shortcut editor");
        if(r.Kind!="choice")return;
        var bar=SettingsPanel.Options(r);
        for(int k=0;k<bar.labels.Length&&!bar.drop;k++){
            if(SettingsPanel.ChoiceBar.Measure(bar.labels[k],bar.font)>bar.edges[k+1]-bar.edges[k]-3)
                throw new Exception("0.9.1 value overflow "+r.Key);
        }
    }
    static void Check90(){
        string ini=Path.GetFullPath("sample/test90-"+Guid.NewGuid().ToString("N")+".ini");
        var p=new SettingsPanel(ini){cpu="Core Ultra 7 270K Plus",gpu="GeForce RTX 5070 Ti",ram="64",vram="16"};
        var sent=new List<string>();p.Send=sent.Add;
        var rows=File.ReadAllLines("sample/menu90.tsv");
        foreach(var line in rows)p.Receive(line);
        p.Receive("PRESETS\tНатив\tНатив\tУльтра");p.Receive("SYNC\t1");p.Receive("SHOW");
        Require(p.Current.Key=="frame_generation"&&p.Current.Id=="g24","0.9.0 selects generation by stable name");
        int count=0;
        foreach(bool english in new[]{false,true}){
            p.SetMenuLanguage(english);
            for(int j=0;j<=7;j++){
                p.Go(j);
                foreach(var r in p.List){
                    if(SettingsPanel.ChoiceBar.Measure(r.Title,p.LabelSize(r))>p.LabelWidth(r))
                        throw new Exception("New label does not fit "+r.Key+" "+r.Title);
                    if(r.Kind=="choice"&&!SettingsPanel.Options(r).drop){
                        var bar=SettingsPanel.Options(r);
                        for(int k=0;k<bar.labels.Length;k++)
                            if(SettingsPanel.ChoiceBar.Measure(bar.labels[k],bar.font)>bar.edges[k+1]-bar.edges[k]-3)
                                throw new Exception("Value overlap "+r.Key);
                    }
                    count++;
                }
            }
            p.Go(2);
            Require(p.List.Count==18&&p.List[9].Key=="reflex"&&p.List.Skip(10).All(r=>r.Key.StartsWith("neural_rendering_")),"eight DLSS controls below Reflex");
            p.Wheel(-1200);
            Render(p,english?"sample/dlss90en.png":"sample/dlss90.png");
            p.SetQuery("DLSS 5");
            Require(p.List.Count(r=>r.Key.StartsWith("neural_rendering_"))==9,"find model size and eight NR controls");
            p.ActionKey(32);
            p.Go(1);Render(p,english?"sample/graphics90en.png":"sample/graphics90.png");
            p.Go(5);Require(p.List[7].Key=="control52"&&p.List[8].Key=="control53","aircraft toggles near PC actions");
            Render(p,english?"sample/flight90en.png":"sample/flight90.png");
        }
        p.SetMenuLanguage(false);p.Go(0);
        Render(p,"sample/screen90.png");
        p.SetQuery("Плавная подача кадров");
        sent.Clear();p.ActionKey(16);Require(sent.Contains("SET g8 1"),"pacing defaults on and toggles off");
        p.SetQuery("Стиль DLSS 5");sent.Clear();p.ActionKey(8);
        Require(sent.Contains("SET g17 2"),"DLSS style maps to native code");
        p.ActionKey(32);p.Go(0);
        p.PointerDown(new Point(754,431),754,System.Windows.Input.MouseButton.Left,true);
        Require(p.Picking&&p.Current.Key=="panel_key"&&p.pickY+20*p.PickHeight<=p.height-44,"FPS shortcut fits screen");
        Render(p,"sample/keys90.png");
        sent.Clear();
        p.PointerDown(new Point(622,p.pickY+19*p.PickHeight+10),622,System.Windows.Input.MouseButton.Left,true);
        Require(sent.Contains("SET g53 20")&&!p.Picking,"last key option selectable");
        Require(count>=420,"0.9.0 label width RU/EN "+count);
        if(File.Exists(ini))File.Delete(ini);
    }
    static void Check81(){
        var ini=Path.GetFullPath("sample/test81-"+Guid.NewGuid().ToString("N")+".ini");
        var p=new SettingsPanel(ini);
        p.cpu="Core Ultra 7 270K Plus";p.ram="64";p.gpu="GeForce RTX 5070 Ti";
        var sent=new List<string>();p.Send=sent.Add;
        foreach(var line in File.ReadAllLines("sample/menu81.tsv"))p.Receive(line);
        p.vram="16";
        p.Receive("PRESETS\tУльтра Плюс PS5 Pro\tНатив\tУльтра Плюс PS5 Pro");
        p.Go(1);Render(p,"sample/textures811.png");p.Go(2);
        int checkedLabels=0;
        foreach(bool en in new[]{true,false}){
            p.SetMenuLanguage(en);
            for(int section=0;section<=7;section++){
                p.Go(section);
                foreach(var row in p.List){
                    if(SettingsPanel.ChoiceBar.Measure(row.Title,p.LabelSize(row))>p.LabelWidth(row))
                        throw new Exception("title overflows "+row.Title);
                    if(row.Key=="texture_detail"){
                        var bar=SettingsPanel.Options(row);
                        Require(!bar.drop&&bar.Left-236-SettingsPanel.ChoiceBar.Measure(row.Title,p.LabelSize(row))-13>=20,"texture spacing with marker");
                    }
                    checkedLabels++;
                }
            }
        }
        Require(checkedLabels>300,"measured RU/EN label bounds incl. hover and marker "+checkedLabels);
        p.Receive("PRESETS\tNative\tNative\tPerformance");p.Receive("SYNC\t1");p.Receive("SHOW");
        p.Go(2);
        Require(p.List.Count(r=>r.Key=="frame_generation")==1,"one generator multiplier row");
        p.SetQuery("NIS");
        Require(p.Current.Key=="upscaler_sharpener"&&p.Current.Values.Last()=="NIS","NIS found");
        p.SetIndex(3);Require(sent.Last()=="SET g11 3","NIS action");
        p.ActionKey(32);p.Go(0);
        while(p.Current.Key!="frame_rate"&&p.Current!=p.List.Last())p.ActionKey(2);
        Require(p.Current.Key=="frame_rate"&&p.Current.Values.Last()=="120","120 FPS option");
        p.SetIndex(5);Require(sent.Last()=="SET g7 5","120 FPS action");
        Render(p,"sample/limit81.png");
        p.Go(2);p.SetIndex(3);
        foreach(var row in p.List){
            if(row.Key=="upscaler")row.At=2;
            if(row.Key=="upscaler_mode")row.At=1;
            if(row.Key=="frame_generator")row.At=1;
        }
        p.Receive("FG\tDLSS 3×\tDLSS, FSR\tDLSS\t\t\t\t");
        Require(p.GenerationLine().Contains("DLSS 3×")&&p.GenerationLine().Contains("DLSS, FSR"),"actual running rate and ready list");
        Render(p,"sample/dlss81.png");
        p.SetMenuLanguage(true);Render(p,"sample/dlss81-en.png");
        var bounds=p.GameBounds(0,0,2560,1440);
        Require(bounds.Width==902&&bounds.Height==722,"F10 at 1440p 100%");
        var scaled=new RenderTargetBitmap(902,722,96,96,PixelFormats.Pbgra32);
        var scene=new DrawingVisual();
        using(var dc=scene.RenderOpen()){dc.DrawRectangle(new VisualBrush(p),null,new Rect(0,0,902,722));}
        scaled.Render(scene);var encoder=new PngBitmapEncoder();encoder.Frames.Add(BitmapFrame.Create(scaled));
        using(var fileStream=File.Create("sample/match81.png"))encoder.Save(fileStream);
        p.SetMenuLanguage(false);
        p.List.First(r=>r.Key=="frame_generator").At=2;
        p.Receive("FG\tFSR 2×\tDLSS, FSR\tDLSS\tМаксимум 2× для FSR. Для 3× выбери DLSS.\tFSR supports up to 2x.\t\t");
        Require(p.GenerationLine().Contains("FSR 2×")&&p.GenerationTip(p.Current).Contains("Максимум"),"real FSR 2x despite 3x requested");
        Render(p,"sample/limited81.png");
        p.ActionKey(2);p.Receive("FG\t\t\t\t\t\tНужен перезапуск.\tRestart required.");
        Require(p.GenerationTip(p.Current)=="Нужен перезапуск."&&p.GenerationLine().Contains("Выкл."),"generator stopped");
        p.SetMenuLanguage(true);
        Require(p.GenerationTip(p.Current)=="Restart required.","generator language change");
        p.SetQuery("Shift");Require(p.List.Any(r=>r.Id=="c14"),"keyboard after upstream menu split");
        p.SetQuery("NIS");Render(p,"sample/search81.png");
        File.Delete(ini);
    }
    static void Check25(){
        var ini=Path.GetFullPath("sample/test25-"+Guid.NewGuid().ToString("N")+".ini");
        var p=new SettingsPanel(ini);
        p.cpu="Core Ultra 7 270K Plus";p.ram="64";p.gpu="GeForce RTX 5070 Ti";
        var sent=new List<string>();p.Send=sent.Add;
        foreach(var line in File.ReadAllLines("sample/menu25.tsv"))p.Receive(line);
        p.Receive("PRESETS\tНатив\tНатив\tУльтра");p.Receive("SYNC\t1");p.Receive("SHOW");
        p.Go(5);
        Require(p.List.Count==53&&p.Current.Key=="left_stick_sensitivity","4 controller controls + 49 KBM");
        Require(p.List[4].Id=="c0"&&p.List[18].Id=="c14"&&p.List[23].Id=="c19","KBM IDs stable");
        Require(p.List[0].Values.Length==15&&p.List[0].Values.Last()=="200%","stick range incl defaults");
        Render(p,"sample/controls25.png");
        p.SetIndex(9);Require(sent.Last()=="SET g41 9","left stick sensitivity");
        p.ActionKey(2);p.SetIndex(2);Require(sent.Last()=="SET g42 2","left stick quadratic");
        p.ActionKey(2);p.SetIndex(2);Require(sent.Last()=="SET g43 2","right stick sensitivity");
        p.ActionKey(2);p.SetIndex(1);Require(sent.Last()=="SET g44 1","right stick linear");
        p.SetQuery("геймпад");Require(p.List.Count(r=>r.Key.Contains("_stick_"))==4,"stick search");
        p.ActionKey(32);p.OpenPresets();Render(p,"sample/profiles25.png");
        p.PresetClick(new Point(550,135),false);Require(p.dialog==1,"cannot remove active profile");
        p.PresetClick(new Point(550,180),false);Require(p.dialog==5&&p.target=="Ультра","inactive deletion confirms");
        p.ActionKey(32);p.PresetClick(new Point(310,307),false);
        Require(p.dialog==2&&sent.Last()=="NAMING 1","save as on left half");
        p.ActionKey(32);p.ActionKey(32);p.SetMenuLanguage(true);
        p.OpenPresets();Render(p,"sample/profiles25-en.png");p.ActionKey(32);
        p.Receive("SYNC\t0");p.OpenPresets();p.PresetClick(new Point(310,307),false);
        Require(p.dialog==3,"Americas has manual Save");
        File.Delete(ini);
    }
    static void Check24(){
        var file=Path.GetFullPath("sample/test24-"+Guid.NewGuid().ToString("N")+".ini");
        var p=new SettingsPanel(file);
        p.cpu="Core Ultra 7 270K Plus";p.ram="64";p.gpu="GeForce RTX 5070 Ti";
        var sent=new List<string>();p.Send=sent.Add;
        var rows=File.ReadAllLines("sample/menu23.tsv");
        foreach(var row in rows)p.Receive(row);
        p.Receive("PRESETS\tНатив\tНатив\tУльтра");
        p.Go(5);p.Wheel(-1800);
        string previous=p.Current.Id;
        var left=System.Windows.Input.MouseButton.Left;
        p.PointerDown(new Point(540,32),0,left,true);
        Require(sent.Last()=="NAMING 1"&&!p.moving,"search focus in header");
        p.SetQuery("камера");Render(p,"sample/search24.png");
        Require(p.List.Any(r=>r.Id=="c27")&&p.List.Any(r=>r.Id=="x4"),"camera search across pages");
        p.Receive("SHOW");Require(p.query=="камера","query retained after reopen");
        p.Receive("FIND");p.Receive("TYPE\t8\t0");
        Require(p.page==5&&p.Current.Id==previous,"clear restores original selection");
        p.SetQuery("шифт");Require(p.Current.Id=="c14","Shift alias");
        p.PointerDown(new Point(763,144),0,left,true);
        Require(sent.Last()=="SET c14 0","direct rebind");
        foreach(var row in rows)p.Receive(row);
        p.SetQuery("R");Require(p.List.Count==1&&p.Current.Id=="c18","literal key");
        p.SetQuery("пробел");Require(p.List.Any(r=>r.Id=="c19")&&p.List.Any(r=>r.Id=="c33"),"multi-key Space");
        p.SetQuery("инверсия");p.ActionKey(16);Require(sent.Last()=="SET c2 1","direct switch");
        p.SetQuery("бег");Render(p,"sample/run24.png");
        Require(p.List[1].Id=="c3","sprint mode follows exact title match");
        p.PointerDown(new Point(770,200),0,left,true);
        Require(sent.Last()=="SET c3 3","choice hit geometry in results");
        p.SetQuery("размер шрифта");p.SetIndex(4);Require(p.Current.Value=="16 пкс","interface setting");
        p.SetQuery("ФПС");Require(p.List.Any(r=>r.Key=="perf_alerts"),"FPS alias");
        p.SetQuery("ничегонет123");Render(p,"sample/empty24.png");
        Require(p.Current==null,"empty results");
        p.ActionKey(32);Require(p.page==5&&p.Current.Id==previous,"escape restores page");
        p.SetQuery("тени");p.Wheel(-960);var id=p.Current.Id;
        foreach(var row in rows)p.Receive(row);
        p.Receive("SHOW");Require(id==p.Current.Id&&p.query=="тени","snapshot keeps query and selection");
        p.SetMenuLanguage(true);p.SetQuery("прыжок");Require(p.Current.Id=="c19","RU query in English");
        p.SetQuery("DLSS");Render(p,"sample/search24-en.png");
        p.PointerDown(new Point(655,32),0,left,true);
        Require(p.page==5&&p.Current.Id==previous,"clear button");
        p.SetQuery("vsh1");p.ActionKey(16);
        Require(p.page==8&&p.scheduled==null,"maintenance opened without automatic cleanup");
        p.Go(5);p.Receive("FIND");Render(p,"sample/idle24.png");
        p.Receive("TYPE\t49\t0");Require(p.query=="1","TYPE input");
        p.Receive("TYPE\t8\t0");Require(p.page==5&&p.query=="","backspace clears search");
        p.Receive("FIND");p.SetQuery("Shift");p.OpenPresets();
        Require(sent.Last()=="NAMING 0","preset owns text input");
        File.Delete(file);
    }
    static void Check23(){
        var p=new SettingsPanel(Path.GetFullPath("sample/test23-"+Guid.NewGuid().ToString("N")+".ini"));
        p.cpu="Core Ultra 7 270K Plus";p.ram="64";p.gpu="GeForce RTX 5070 Ti";
        var sent=new List<string>();p.Send=sent.Add;
        foreach(var row in File.ReadAllLines("sample/menu23.tsv"))p.Receive(row);
        p.Receive("PRESETS\tНатив\tНатив\tУльтра");
        p.Go(0);
        Require(p.List.Count==13&&p.List[6].Key=="perf_alerts"&&p.List[7].Key=="pc_memory","display options in Screen");
        for(int i=0;i<6;i++)p.ActionKey(2);
        p.SetIndex(1);Require(sent.Last()=="SET g40 2","always");
        p.SetIndex(2);Require(sent.Last()=="SET g40 3","off");
        p.SetIndex(0);Require(sent.Last()=="SET g40 1","auto");
        p.Wheel(-600);p.ActionKey(2);
        p.Receive("ADVISOR\t12.6/15.5\tgpu/97/res");
        Require(p.List.Count(p.HdrLocked)==4,"HDR sliders dim while off");
        int n=sent.Count;p.SetIndex(1);Require(n==sent.Count,"blocked HDR edit writes nothing");
        Render(p,"sample/screen23-off.png");
        for(int i=0;i<4;i++)p.ActionKey(1);
        Require(p.Current.Key=="hdr","HDR switch");
        p.ActionKey(16);Require(p.List.Count(p.HdrLocked)==0,"HDR controls enabled");
        foreach(int choice in new[]{7,11,11,6}){
            p.ActionKey(2);p.SetIndex(choice);
            Require(sent.Last()=="SET "+p.Current.Id+" "+choice,"HDR choice "+p.Current.Key);
        }
        for(int i=0;i<6;i++)p.ActionKey(1);
        Render(p,"sample/screen23.png");
        var previous=FramePixels(p);
        p.Receive("ADVISOR\t15.3/15.5\tvram/15.3/15.5/textures");
        Require(!previous.SequenceEqual(FramePixels(p)),"live VRAM meter");
        p.SetMenuLanguage(true);Render(p,"sample/screen23-en.png");
    }
    static void Check22(){
        var p=new SettingsPanel(Path.GetFullPath("sample/test22-"+Guid.NewGuid().ToString("N")+".ini"));
        var sent=new List<string>();p.Send=sent.Add;
        p.cpu="Core Ultra 7 270K Plus";p.ram="64";p.gpu="GeForce RTX 5070 Ti";p.modelPresent=true;
        var lines=File.ReadAllLines("sample/menu23.tsv");
        Action<int> refresh=extra=>{
            foreach(var row in lines)if(row!="END")p.Receive(row);
            p.Receive("COMPARE\tУльтра\t137");
            if(extra>=0){
                p.Receive("DIFF\tg13\tg13\tneural_rendering\t1\t2\toff\ton");
                p.Receive("DIFF\tg12\tg12\tray_reconstruction\t1\t2\toff\ton");
                p.Receive("DIFF\tg55\tg55\tasync_compute_enabled\t2\t0\ton\tdefault");
            }
            for(int i=0;i<extra;i++)p.Receive("DIFF\tk_key"+i+"\t\tKey"+i+"\t-1\t-1\tQ\tE");
            p.Receive("END");p.Receive("PRESETS\tУльтра\tНатив\tУльтра");
        };
        refresh(0);p.OpenPresets();
        Require(p.dialog==6,"modified preset opens comparison");
        var pt=new Point(650,399);
        p.PresetClick(pt,false);Require(sent.Count==0,"cannot submit empty selection");
        p.PresetClick(new Point(310,193),false);Render(p,"sample/compare22.png");
        p.PresetClick(pt,false);p.PresetClick(pt,false);
        Require(sent.Single()=="PRESET\tPICK\tУльтра\t137\tg13","one selection only and busy guard");
        p.Receive("SAVED\tOK");p.OpenPresets();
        p.PresetClick(new Point(380,398),false);Require(p.dialog==0&&sent.Count==1,"keep current without writing");
        p.OpenPresets();p.PresetClick(new Point(775,106),false);
        Require(p.dialog==1,"my presets available");p.ActionKey(32);
        p.OpenPresets();p.PresetClick(new Point(760,345),false);p.PresetClick(pt,false);
        Require(sent.Last().EndsWith("\tg13,g12,g55"),"select all");
        p.Receive("SAVED\tOK");refresh(13);p.OpenPresets();
        p.Wheel(-1200);p.PresetClick(new Point(240,432),false);
        p.SetMenuLanguage(true);Render(p,"sample/compare22-en.png");
        p.PresetClick(new Point(650,533),false);
        Require(sent.Last().EndsWith("\tk_key12"),"scroll and select last");
        p.Receive("PRESET_ERROR\tНастройки изменились.");p.ActionKey(32);
        refresh(0);p.OpenPresets();
        p.ActionKey(2);p.ActionKey(16);p.ActionKey(1);p.ActionKey(1);p.ActionKey(16);
        Require(sent.Last().EndsWith("\tg13"),"pad and keyboard checkbox and apply");
        p.Receive("SAVED\tOK");refresh(-1);p.OpenPresets();
        Require(p.dialog==1,"matching settings return to normal list");
    }
    static void Check18(){
        var file=Path.GetFullPath("sample/test18-"+Guid.NewGuid().ToString("N")+".ini");
        var p=new SettingsPanel(file);
        p.cpu="Core Ultra 7 270K Plus";p.ram="64";p.gpu="GeForce RTX 5070 Ti";
        var sent=new List<string>();p.Send=sent.Add;
        foreach(var line in File.ReadAllLines("sample/menu23.tsv"))p.Receive(line);
        p.Receive("PRESETS\tНатив\tНатив\tУльтра");
        Require(p.Current.Key=="frame_generation","keep generation selected");
        p.ActionKey(1);p.ActionKey(1);
        Require(p.Current.Key=="neural_rendering"&&p.Current.At==0,"NR off by default");
        p.modelPresent=false;p.ActionKey(16);
        Require(sent.Count==0&&p.NeuralState()=="Нет модели","missing DLL");
        foreach(var gpu in new[]{"GeForce RTX 2080","GeForce RTX 3070","GeForce RTX 4070 Ti","GeForce RTX 4070 Ti SUPER"}){
            p.gpu=gpu;p.compatPresent=false;p.ActionKey(16);
            Require(sent.Count==0&&p.NeuralState()=="Нет модели","missing openNR "+gpu);
            if(gpu=="GeForce RTX 3070")Shot(p,"missing3070");
            p.compatPresent=true;p.ActionKey(16);
            Require(sent.Single()=="SET g13 2","compat enable "+gpu);
            p.ActionKey(16);Require(sent.Last()=="SET g13 1","compat disable "+gpu);sent.Clear();
        }
        p.Receive("NR\tInvalid openNR DLL. Reinstall via Get Runtimes");
        Require(p.NeuralState()=="Проверь DLL","bad compat model");
        p.Receive("NR\t");p.gpu="GeForce RTX 5070 Ti";p.ActionKey(16);
        Require(sent.Count==0,"compat alone cannot enable NGX");
        p.modelPresent=true;p.compatPresent=false;
        p.gpu="GeForce RTX 5070 Ti";p.Go(2);Shot(p,"dlss18");
        p.ActionKey(16);Require(sent.Last()=="SET g13 2","NR native enable");
        p.Receive("NR\tWaiting for depth and motion vectors from DLSS, FSR or XeSS.");
        Require(p.NeuralState()=="Ожидание кадра","waiting is not active");
        p.ActionKey(2);p.SetIndex(1);Require(sent.Last()=="SET g14 2","75% NR");
        p.Receive("NR\tActive at 75% resolution.");Require(p.NeuralState()=="Активно · 75%","driver confirmed");
        p.SetMenuLanguage(true);Shot(p,"dlss18en");
        p.SetIndex(3);Require(sent.Last()=="SET g14 4","25% NR");p.SetIndex(2);Require(sent.Last()=="SET g14 3","50% NR");
        p.SetIndex(0);Require(sent.Last()=="SET g14 1","100% NR");
        p.Receive("NR\tUpdate the NVIDIA driver for Neural Rendering. Restart to retry.");
        Require(p.NeuralState()=="Update driver","driver diagnostic");
        p.SetMenuLanguage(false);p.Go(6);Shot(p,"launch18");
        foreach(int i in new[]{14,15,8,9,10,11,12,13}){
            Require(p.Current.Id=="x"+i&&p.Current.At==(i==14?1:0),"native launch default x"+i);
            p.ActionKey(16);Require(sent.Last()=="SET x"+i+(i==14?" 0":" 1"),"launch setting "+i);
            p.ActionKey(2);
        }
    }
    static void Check19(){
        string folder=Path.GetFullPath("sample/service-"+Guid.NewGuid().ToString("N"));
        var dir=Directory.CreateDirectory(Path.Combine(folder,"shaders","aa"));
        var menu=Path.Combine(folder,"ui.ini");
        var p=new SettingsPanel(menu);
        p.Send=s=>{throw new Exception("Unexpected game command "+s);};
        p.cpu="Core Ultra 7 270K Plus";p.gpu="GeForce RTX 5070 Ti";p.ram="64";
        foreach(var line in File.ReadAllLines("sample/menu23.tsv"))p.Receive(line);
        var left=System.Windows.Input.MouseButton.Left;
        var orig=p.GameBounds(-1080,-417,2560,1440);
        Require(p.CanMove(new Point(42,40))&&!p.CanMove(new Point(530,40))&&p.CanMove(new Point(458,40))&&!p.CanMove(new Point(260,40))
            &&!p.CanMove(new Point(732,40))&&!p.CanMove(new Point(792,40)),"button exclusions");
        p.PointerDown(new Point(42,40),-1020,left,true,-358);
        p.MoveTo(-720,-248);p.FinishDrag();
        Rect moved=new SettingsPanel(menu).GameBounds(-1080,-417,2560,1440);
        Require(moved.X==orig.X+300&&moved.Y==orig.Y+110,"drag offset persists on negative monitor");
        Rect small=p.GameBounds(0,0,800,540);
        Require(small.X>=12&&small.Y>=12&&small.Right<=788&&small.Bottom<=528,"saved position fits smaller output");
        Require(p.GameBounds(-1080,-417,2560,1440)==moved,"restore position after resize");
        Func<char,string> fname=c=>Path.Combine(dir.FullName,new string(c,62));
        Action<char,string> seed=(c,id)=>File.WriteAllText(fname(c),id+"12345678DXBC");
        seed('a',"VSH1");seed('b',"VSH2");seed('c',"VSH5");seed('d',"VSH6");seed('e',"VSH1");
        seed('g',"VSH2");File.WriteAllText(fname('f'),"VSH2invalid-body");
        Directory.CreateDirectory(Path.Combine(folder,"pipelines"));
        var pipeline=Path.Combine(folder,"pipelines","keep");File.WriteAllText(pipeline,"VSH112345678DXBC");
        p.report=ShaderScan.Inspect(folder);
        Require(p.report.Count==3&&p.report.Bytes==48&&p.report.Pipelines==16,"filter by folder, hash, format and shader body");
        p.Go(6);p.ActionKey(128);Require(p.page==8,"service follows experiments");
        Render(p,"sample/maintenance.png");
        p.PointerDown(new Point(541,496),540,left,true);
        Require(p.serviceConfirm&&p.scheduled==null,"confirm before scheduling");
        Render(p,"sample/maintenance-confirm.png");
        p.ActionKey(16);Require(!p.serviceConfirm&&p.scheduled==null,"Enter defaults to cancel");
        p.ActionKey(16);p.ActionKey(8);p.ActionKey(16);
        Require(p.scheduled==p.report&&File.Exists(fname('a')),"schedule without deleting");
        p.Receive("SHOW");p.ActionKey(16);
        Require(p.scheduled==null,"cancel after reopening");
        p.ActionKey(128);Require(p.page==7,"interface follows service");
        p.ActionKey(64);p.SetMenuLanguage(true);Render(p,"sample/maintenance-en.png");
        p.PointerDown(new Point(541,496),540,left,true);
        p.PointerDown(new Point(641,p.height/2+68),641,left,true);
        Require(p.scheduled==p.report&&!p.serviceConfirm,"mouse confirms only with explicit second click");
        p.PointerDown(new Point(541,496),540,left,true);
        Require(p.scheduled==null&&!p.serviceConfirm,"mouse cancels pending cleanup");
        Require(p.report.RemoveApproved(()=>true)==0,"do not clean during play");
        seed('e',"VSH5");seed('1',"VSH2");
        Require(p.report.RemoveApproved(()=>false)==32&&!File.Exists(fname('a'))&&!File.Exists(fname('b'))
            &&File.Exists(pipeline)&&"cdefg1".All(c=>File.Exists(fname(c))),"remove approved legacy entries only");
    }
    static void Check17(){
        var file=Path.GetFullPath("sample/test17-"+Guid.NewGuid().ToString("N")+".ini");
        var p=new SettingsPanel(file);
        p.cpu="Core Ultra 7 270K Plus";p.ram="64";p.gpu="GeForce RTX 5070 Ti";
        var sent=new List<string>();p.Send=sent.Add;
        foreach(var line in File.ReadAllLines("sample/menu23.tsv"))p.Receive(line);
        p.Receive("PRESETS\tНатив\tНатив\tУльтра");
        p.Go(6);
        Require(p.List.Count(r=>r.Key=="frame_warp")==1&&p.List.Count(r=>r.Id.StartsWith("x"))==16,"single Frame Warp and 16 startup settings");
        p.ActionKey(2);p.ActionKey(2);
        p.ActionKey(16);Require(sent.Last()=="SET x8 1","priority on");
        p.ActionKey(16);Require(sent.Last()=="SET x8 0","priority off");
        for(int i=0;i<9;i++)p.ActionKey(2);
        Require(p.Current.Key=="frame_warp","Frame Warp row");
        int n=sent.Count;
        if(p.Current.Kind=="fixed"){p.ActionKey(16);Require(sent.Count==n,"missing DLL cannot be enabled");}
        Shot(p,"experiments17");
        p.ActionKey(2);Require(p.Current.Key=="frame_warp_reach"&&p.Current.Values.Length==6,"reach choices");
        p.SetIndex(5);Require(sent.Last()=="SET g19 6","reach 4 deg");
        p.SetIndex(2);Shot(p,"reach21");
        while(p.Current.Key!="rain_fix"&&p.Current!=p.List.Last())p.ActionKey(2);
        Require(p.Current.Key=="rain_fix"&&p.Current.Values.Length==3,"rain three states");
        p.SetIndex(2);Require(sent.Last()=="SET g38 2","rain enable");
        p.SetIndex(0);Require(sent.Last()=="SET g38 0","rain follows launcher");Shot(p,"rain21");
        for(int i=0;i<5;i++)p.ActionKey(2);
        p.SetMenuLanguage(true);Shot(p,"warp17en");p.SetMenuLanguage(false);
        p.Go(5);for(int i=0;i<8;i++)p.ActionKey(2);
        p.Wheel(-120);p.ActionKey(1);
        Require(p.Current.Id=="c8"&&p.Current.Kind=="switch"&&p.Current.Title.Contains("Автоадаптация"),"AutoPadLayout");
        Shot(p,"controls17");
        int initial=p.Current.At;
        p.ActionKey(16);Require(sent.Last()=="SET c8 "+(1-initial),"automatic layout uses native control");
        p.ActionKey(16);Require(sent.Last()=="SET c8 "+initial,"restore original automatic layout");
        p.ActionKey(2);Require(p.Current.Id=="c9"&&p.Current.Kind=="choice","last-device prompts stay independent");
        p.ActionKey(8);Require(sent.Last()=="SET c9 1","independent prompt selection");
    }
    static void Check16(){
        foreach(bool en in new[]{false,true}){
            var file=Path.GetFullPath("sample/test16-"+Guid.NewGuid().ToString("N")+".ini");
            var p=new SettingsPanel(file);
            p.cpu="Core Ultra 7 270K Plus";p.ram="64";p.gpu="GeForce RTX 5070 Ti";
            var sent=new List<string>();p.Send=sent.Add;
            foreach(var line in File.ReadAllLines("sample/menu23.tsv"))p.Receive(line);
            p.Receive("PRESETS\tНатив\tНатив\tУльтра");
            p.SetMenuLanguage(en);
            int rows=0,picks=0;
            for(int page=0;page<=6;page++){
                p.Go(page);
                while(p.Current!=p.List[0])p.ActionKey(1);
                for(int i=0;i<p.List.Count;i++){
                    if(i!=0)p.ActionKey(2);
                    var r=p.List[i];
                    if(p.Current!=r)throw new Exception("selection "+r.Key);
                    if(r.Kind!="choice")continue;
                    int old=r.At;rows++;
                    var bar=SettingsPanel.Options(r);
                    if(bar.labels.Distinct().Count()!=r.Values.Length)throw new Exception("ambiguous "+r.Key);
                    double y=116+Math.Min(i,9)*42+21;
                    for(int k=0;k<bar.labels.Length;k++){
                        if(SettingsPanel.ChoiceBar.Measure(bar.labels[k],bar.font)>bar.edges[k+1]-bar.edges[k]-3)
                            throw new Exception("clipped "+r.Key+" "+bar.labels[k]);
                        double x=(bar.edges[k]+bar.edges[k+1])/2.0;
                        var pt=new Point(x,y);sent.Clear();r.At=(k+1)%bar.labels.Length;
                        if(bar.drop){
                            p.PointerDown(new Point(740,y),740,System.Windows.Input.MouseButton.Left,true);
                            if(!p.Picking)throw new Exception("choice list "+r.Key);
                            pt=new Point(612,p.pickY+34*k+17);
                        }
                        p.PointerMove(pt,pt.X);
                        p.PointerDown(pt,pt.X,System.Windows.Input.MouseButton.Left,true);
                        if(sent.Single()!="SET "+r.Id+" "+r.Codes[k]||r.At!=k)
                            throw new Exception("wrong code "+r.Key+" "+k);
                        picks++;
                    }
                    sent.Clear();
                    p.PointerDown(new Point(301,y),301,System.Windows.Input.MouseButton.Left,true);
                    if(sent.Count!=0)throw new Exception("label changed "+r.Key);
                    r.At=old;
                    p.ActionKey(8);p.ActionKey(4);
                    if(r.At!=old)throw new Exception("arrow mismatch "+r.Key);
                }
            }
            Require(rows==88&&picks==495,(en?"EN":"RU")+" 88 groups, 495 pointer targets, codes, labels and arrows");
            p.Go(3);
            while(p.Current!=p.List[0])p.ActionKey(1);
            int[] demo={3,4,3,2,1,3,0,2};
            for(int i=0;i<demo.Length;i++)p.List[i].At=demo[i];
            p.ActionKey(2);Shot(p,en?"choices16en":"choices16");
            if(!en){
                p.Go(2);while(p.Current!=p.List[0])p.ActionKey(1);
                p.ActionKey(2);Shot(p,"dlss16");
                p.Go(1);while(p.Current!=p.List[0])p.ActionKey(1);
                for(int k=0;k<7;k++)p.ActionKey(2);Shot(p,"render16");
            }
        }
    }
    static byte[] FramePixels(FrameworkElement element){
        var image=PanelWindow.Raster(element);
        var bytes=new byte[image.PixelWidth*image.PixelHeight*4];
        image.CopyPixels(bytes,image.PixelWidth*4,0);
        return bytes;
    }
    static void CheckRedraw(){
        var sent=new List<string>();
        var p=new SettingsPanel(Path.GetFullPath("sample/test-redraw-"+Guid.NewGuid().ToString("N")+".ini"));
        p.Send=sent.Add;
        foreach(var row in File.ReadAllLines("sample/menu23.tsv"))p.Receive(row);
        p.Receive("SHOW");
        var frame=FramePixels(p);
        p.Receive("INPUT\t2\t0");
        var down=FramePixels(p);
        Require(!down.SequenceEqual(frame),"F10 Down redraws selection");
        p.Receive("INPUT\t16\t0");
        var entered=FramePixels(p);
        Require(sent.Single().StartsWith("SET ")&&!entered.SequenceEqual(down),"F10 Enter redraws value");
        p.Receive("INPUT\t128\t0");
        var tab=FramePixels(p);
        Require(!tab.SequenceEqual(entered),"F10 Tab redraws section");
        p.PointerDown(new Point(120,92),120,System.Windows.Input.MouseButton.Left,true);
        var click=FramePixels(p);
        Require(p.page==0&&!click.SequenceEqual(tab),"F10 mouse click redraws page");
        p.PointerMove(new Point(480,240),480);
        var hover=FramePixels(p);
        Require(!click.SequenceEqual(hover),"F10 pointer redraws highlight");
        p.Receive("WHEEL\t-120");
        Require(!FramePixels(p).SequenceEqual(hover),"F10 wheel redraws highlight");
        var perf=new PerfPanel();
        perf.Receive("F9\t1\t100\tfps=31\tfg=93\tms=32.2");
        var low=FramePixels(perf);
        perf.Receive("F9\t1\t100\tfps=58\tfg=174\tms=17.2");
        Require(!low.SequenceEqual(FramePixels(perf)),"F9 values redraw without a size change");
        var card=new TrialCard();
        card.Update(15,false);
        var fifteen=FramePixels(card);card.Update(14,false);
        Require(!fifteen.SequenceEqual(FramePixels(card)),"fullscreen countdown redraws");
    }
    static void Check14(){
        var path=Path.GetFullPath("sample/ui14-"+Guid.NewGuid().ToString("N")+".ini");
        File.WriteAllText(path,"8,3,2,0,1,1");
        Require(new SettingsPanel(path).scale==115,"legacy 115%");
        File.WriteAllText(path,"0,3,2,0,1,1");
        var panel=new SettingsPanel(path);
        var sent=new List<string>();panel.Send=sent.Add;
        panel.gpu="GeForce RTX 5070 Ti";panel.cpu="Core Ultra 7 270K Plus";panel.ram="64";
        foreach(var row in File.ReadAllLines("sample/menu14.tsv"))panel.Receive(row);
        panel.Receive("PRESETS\tмой1\tмой1\tмой 2");
        panel.Go(7);Require(panel.scale==75,"legacy 75%");
        Render(panel,"sample/ru14.png");
        var start=panel.GameBounds(-1080,-417,2560,1440);
        Require(start.X==-1068&&start.Y==-405,"12px fixed origin");
        panel.ScaleStart(710,SettingsPanel.TrackLeft);
        var rect=start;
        for(int i=1;i<=360;i++){
            panel.ScaleMove(710+i);
            var next=panel.GameBounds(-1080,-417,2560,1440);
            RequireStep(next.X==start.X&&next.Y==start.Y&&next.Width>=rect.Width&&next.Width<=rect.Width+2);
            rect=next;
        }
        for(int i=0;i<60;i++)panel.ScaleMove(1070);
        Require(panel.GameBounds(-1080,-417,2560,1440)==rect&&File.ReadAllText(path)=="0,3,2,0,1,1","steady while held, no writes");
        for(int i=359;i>=0;i--){
            panel.ScaleMove(710+i);
            var next=panel.GameBounds(-1080,-417,2560,1440);
            RequireStep(next.Width<=rect.Width&&next.Width>=rect.Width-2);
            rect=next;
        }
        panel.FinishDrag();Require(panel.scale==75,"smooth return");
        panel.ActionKey(8);Require(panel.scale==76,"1% keyboard step");panel.ActionKey(4);
        Require(!SettingsPanel.InHeader(new Point(208,42))&&SettingsPanel.InHeader(new Point(254,42))&&!SettingsPanel.InHeader(new Point(475,42)),"preset header hit area");
        panel.OpenPresets();Render(panel,"sample/list14.png");
        panel.PresetClick(new Point(550,135),false);
        Require(panel.dialog==5&&panel.target=="мой1","trash opens confirmation");
        Render(panel,"sample/delete14.png");
        panel.ActionKey(16);Require(panel.dialog==1&&sent.Count==0,"default Enter cancels delete");
        panel.PresetClick(new Point(550,180),false);
        panel.PresetClick(new Point(490,256),false);
        Require(sent.Single()=="PRESET\tDELETE\tмой 2","delete selected name only");
        panel.Receive("PRESETS\tмой1\tмой1");panel.Receive("SAVED\tOK");
        panel.SetMenuLanguage(true);Render(panel,"sample/en14.png");
        int rows=0;
        for(int i=0;i<8;i++){
            panel.Go(i);
            foreach(var r in panel.List){
                if(System.Text.RegularExpressions.Regex.IsMatch(r.Title+r.Help+String.Join("",r.Values),"[А-Яа-яЁё]"))throw new Exception("RU remains "+r.Key);
                rows++;
            }
        }
        Require(rows>140&&new SettingsPanel(path).english,"English saved, rows "+rows);
        panel.Go(2);Render(panel,"sample/dlss14.png");
        panel.SetMenuLanguage(false);Require(panel.List.Any(r=>r.Title=="Генерация кадров"),"RU restored");
    }
    static void RequireStep(bool ok){if(!ok)throw new Exception("scale oscillation");}
    static void Check15(){
        PanelWindow.CheckTransfer();
        var file=Path.GetFullPath("sample/test15-"+Guid.NewGuid().ToString("N")+".ini");
        var p=new SettingsPanel(file);
        var sent=new List<string>();p.Send=sent.Add;
        p.cpu="Core Ultra 7 270K Plus";p.ram="64";p.gpu="GeForce RTX 5070 Ti";
        foreach(var line in File.ReadAllLines("sample/menu23.tsv"))p.Receive(line);
        p.Go(0);p.ActionKey(2);
        Require(p.Current.Kind=="display"&&p.Current.Values.Length==4,"fullscreen choice");
        Shot(p,"display15");
        p.PointerDown(new Point(740,179),750,System.Windows.Input.MouseButton.Left,true);
        Require(sent.Last()=="SET g1 3","trial requested with embedded pointer");
        p.PointerDown(new Point(630,179),660,System.Windows.Input.MouseButton.Left,true);
        Require(sent.Last()=="SET g1 2","windowed pointer");
        p.ActionKey(4);Require(sent.Last()=="SET g1 1","borderless keyboard");
        p.SetMenuLanguage(true);Shot(p,"display15en");
        var card=new TrialCard();
        card.Update(15,false);Shot(card,"trial15");
        card.Update(3,true);Shot(card,"trial15en");
        var f=new PerfPanel();
        foreach(int mode in new[]{1,2,3}){
            Require(f.Receive("F9\t"+mode+"\t100\tfps=32\tfg=96\tms=31.2\tRender=2560x1440 > 2560x1440\t1% low=28 fps 35.7 ms"),"embedded F9 "+mode);
            Shot(f,"perf15-"+mode);
        }
    }
    static void Shot(FrameworkElement el,string name){
        var image=PanelWindow.Raster(el);
        var bytes=new byte[image.PixelWidth*image.PixelHeight*4];image.CopyPixels(bytes,image.PixelWidth*4,0);
        Require(bytes[3]<100&&bytes[4*(image.PixelWidth*10+12)+3]>100,"alpha "+name);
        var enc=new PngBitmapEncoder();enc.Frames.Add(BitmapFrame.Create(image));
        using(var stream=File.Create("sample/"+name+".png"))enc.Save(stream);
    }
}
internal sealed partial class PanelWindow {
    internal static void CheckTransfer(){
        foreach(bool hud in new[]{true,false}){
            var w=new PanelWindow(-1,hud);
            w.Dispatch("INFRAME 1");
            if(hud)w.Dispatch("F9\t1\t100\tfps=31\tfg=94\tms=32.2");
            else{
                foreach(string row in File.ReadAllLines("sample/menu23.tsv"))w.Dispatch(row);
                w.Dispatch("SHOW");
                w.Dispatch("TRIAL 15");
            }
            if(w.IsVisible)throw new Exception("unexpected window");
            var box=new Bounds{Right=2560,Bottom=1440};
            var measure=Console.Out;
            using(var output=new StringWriter()){
                Console.SetOut(output);
                try{
                    using(var capture=new MemoryStream()){
                        w.PaintFrame(new Position(),box,capture);
                        if(!hud){w.Dispatch("TRIAL 0");w.PaintFrame(new Position(),box,capture);}
                        if(capture.Length!=4*(hud?522*26:456*204+820*656))throw new Exception("incomplete frame");
                        if(hud){
                            foreach(int mode in new[]{0,1,2,3}){
                                w.Dispatch("F9\t"+mode+"\t100\tfps=31\tbuild=86364/117623");
                                w.PaintFrame(new Position(),box,capture);
                            }
                        }
                    }
                    w.Dispatch("HIDE");w.Dispatch("INFRAME 0");
                }finally{Console.SetOut(measure);}
                string text=output.ToString();
                if(hud)foreach(string marker in new[]{"408 37 1076 12","522 67 1019 2","522 67 1019 1371","410 351 2138 12"}){
                    if(!text.Contains("PIXELS "+marker))throw new Exception("Bad embedded progress placement "+text);
                }
                if(!text.Contains("CLEAR")||!text.Contains(hud?"PIXELS 522 26 1019 2":"PIXELS 456 204 1052 618")||
                    (!hud&&!text.Contains("PIXELS 820 656 12 12")))throw new Exception(text);
                Console.WriteLine("OK embedded header, dimensions and clear "+(hud?"F9":"F10"));
            }
        }
    }
}
