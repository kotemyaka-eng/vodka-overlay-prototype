using System;
using System.IO;
using System.Linq;
using System.Collections.Generic;

internal class PatchCheck {
    static int checks;
    static void Check(bool result,string name){
        if(!result)throw new Exception(name);
        Console.WriteLine("OK "+name);checks++;
    }
    // Exercise an upgrade with stock 0.9.2 sources and an existing synced profile.
    static int CheckUpgrade(string home){
        string data=Path.Combine(home,"outside"),standalone=Path.Combine(home,"standalone");
        string src=Path.Combine(home,"vodka"),bundle=Path.Combine(home,"resources");
        var american=new Patch(src,data,Console.WriteLine);
        var official=new Patch(standalone,data,Console.WriteLine,true);
        Patch.Unpack(bundle);
        string previous=Path.Combine(home,"old-menu.exe");
        string menu=Patch.Hash(Path.Combine(bundle,"VodkaMenu.exe"));
        Check(Patch.Hash(previous)=="4BF18308C59672169898785C2891DF34CFB4230035958914179066AA86DA8AC0","verified old menu");
        Check(american.Compatible(bundle,Patch.Revision),"Americas source fingerprint");
        Directory.CreateDirectory(data);
        Directory.CreateDirectory(Path.Combine(data,"presets"));
        string profile=Path.Combine(data,"presets","p-test.vpc");
        string shared=Path.Combine(data,"bindings.ini");
        string config=Path.Combine(home,"launcher-config.json");
        File.WriteAllText(profile,"VPC1 Test\nframe_generation=3\n");
        File.WriteAllText(shared,"MoveUp = W\nPrompts = xbox\n");
        File.WriteAllText(Path.Combine(data,"sync-v1.enabled"),"");
        File.WriteAllText(Path.Combine(data,"ui.ini"),"25,3,2,0,1,1,0");
        string m=Path.Combine(standalone,"VodkaMenu.exe"),a=Path.Combine(american.Release,"VodkaMenu.exe");
        foreach(string target in new[]{standalone,american.Release}){
            Patch.Copy(Path.Combine(bundle,"vodka.exe"),Path.Combine(target,"vodka.exe"));
            Patch.Copy(previous,Path.Combine(target,"VodkaMenu.exe"));
        }
        Patch.Copy(Path.Combine(bundle,"VodkaLauncher.exe"),Path.Combine(standalone,"vodka-launcher.exe"));
        File.WriteAllText(config,new System.Web.Script.Serialization.JavaScriptSerializer().Serialize(new {
            paths=new {larpExe=Path.Combine(standalone,"vodka.exe"),bindings=shared},activeProfile="Test",
            profiles=new {Test=new {settings=new {frame_generation=3}}}
        }));
        var keep=Directory.GetFiles(data,"*",SearchOption.AllDirectories).Concat(new[]{config,Path.Combine(standalone,"vodka.exe"),Path.Combine(standalone,"vodka-launcher.exe"),Path.Combine(american.Release,"vodka.exe")}).ToDictionary(p=>p,Patch.Hash);
        Check(Patch.MatchesRelease(standalone,true)&&Patch.MatchesRelease(src,false),"both patched targets recognized");
        bool locked=false;
        using(var held=File.Open(a,FileMode.Open,FileAccess.Read,FileShare.Read)){
            try{Patch.ApplyAll(official,american,config);}catch(IOException){locked=true;}
        }
        Check(locked&&Patch.Hash(m)==Patch.Hash(previous)&&Patch.Hash(a)==Patch.Hash(previous),"locked menu cannot cause partial upgrade");
        Patch.ApplyAll(official,null,config);
        Check(Patch.Hash(m)==menu&&Patch.Hash(a)==Patch.Hash(previous),"standalone only");
        american.Apply();
        Check(Patch.Hash(a)==menu,"Americas only");
        Patch.Copy(previous,a);Patch.Copy(previous,m);
        Patch.ApplyAll(official,american,config);
        Check(Patch.Hash(m)==menu&&Patch.Hash(a)==menu,"both launchers updated");
        Check(Patch.ApplyAll(official,american,config).Contains("уже"),"repeat is idempotent");
        Check(keep.All(kv=>Patch.Hash(kv.Key)==kv.Value),"settings, keyboard, profiles, launcher and runners unchanged");
        Check(!Directory.Exists(Path.Combine(data,"backups"))&&!Directory.EnumerateDirectories(data,"build-*").Any(),"no backups or build leftovers");
        return 0;
    }
    static int Main(string[] args){
        try{
            string home=Path.GetFullPath(args[0]);
            if(args.Length==2&&args[1]=="--upgrade")return CheckUpgrade(home);
            if(args.Length>1){
                string source=Path.GetFullPath(args[1]);
                string demo=Path.Combine(home,"model-test"),dest=Path.Combine(demo,"dlss",Model.Name);
                Check(Model.Identify("NVIDIA GeForce RTX 5070 Ti")==Model.Card.Ngx&&Model.Identify("NVIDIA RTX 5000 Ada")==Model.Card.Unknown,"RTX 50 detection");
                foreach(string adapter in new[]{"NVIDIA GeForce RTX 2080","NVIDIA GeForce RTX 3070","GeForce RTX 4070 Ti","GeForce RTX 4070 Ti SUPER"}){
                    var card=Model.Identify(adapter);
                    Check(card==Model.Card.Compat,"openNR selected for "+adapter);
                    var note=Model.Import(demo,source,home,card);
                    Check(!File.Exists(dest)&&!File.Exists(Path.Combine(demo,"dlss-nr-compat",Model.Name))&&note.Contains("dlss-nr-compat"),"wrong model refused, hint for "+adapter);
                }
                Model.Import(demo,home,home,Model.Card.Ngx);
                Check(!File.Exists(dest),"missing model is optional");
                string bad=Path.Combine(home,"invalid");
                Directory.CreateDirectory(bad);
                File.WriteAllText(Path.Combine(bad,Model.Name),"invalid model");
                Model.Import(demo,bad,home,Model.Card.Ngx);
                Check(!File.Exists(dest),"invalid model skipped");
                Check(Model.Verified(Path.Combine(source,Model.Name),Model.Card.Ngx),"NVIDIA signed source verified");
                Console.WriteLine(Model.Import(demo,source,home,Model.Card.Ngx));
                Check(Patch.Hash(dest)==Model.Digest,"model copied and verified");
                File.WriteAllText(dest,"existing user copy");
                Model.Import(demo,source,home,Model.Card.Ngx);
                Check(File.ReadAllText(dest)=="existing user copy","existing model never replaced");
                Console.WriteLine("Passed "+checks);return 0;
            }
            string src=Path.Combine(home,"vodka");
            string data=Path.Combine(home,"outside");
            string bundle=Path.Combine(home,"resources");
            var patch=new Patch(src,data,Console.WriteLine);
            Patch.Unpack(bundle);
            Check(patch.Compatible(bundle,Patch.Revision),"recognized installed version");
            Check(patch.Compatible(bundle,Patch.WindowsRevision),"original Windows revision has matching source files");
            var main=Path.Combine(patch.Release,"vodka.exe");
            var bind=Path.Combine(patch.Release,"bindings.ini");
            var hash=Patch.Hash(main);
            var original=File.ReadAllText(bind);
            string standalone=Path.Combine(home,"standalone");
            var vodka=new Patch(standalone,data,Console.WriteLine,true);
            string stock=Path.Combine(standalone,"vodka.exe");
            byte[] stockBytes=File.ReadAllBytes(stock);
            string stockHash=Patch.Hash(stock);
            string settings=Path.Combine(home,"launcher-config.json");
            var serializer=new System.Web.Script.Serialization.JavaScriptSerializer();
            string own=Path.Combine(standalone,"bindings.ini");
            string shared=Path.Combine(data,"bindings.ini");
            var profileDir=Path.Combine(data,"presets");
            Directory.CreateDirectory(profileDir);
            string native=Path.Combine(profileDir,"p-натив.vpc"), ultra=Path.Combine(profileDir,"p-ультра.vpc");
            string marker=Path.Combine(data,"sync-v1.enabled");
            File.WriteAllText(native,"VPC1 Натив\nmenu_key=121\nupscaler_mode=native\nray_reconstruction=on\n[bindings]\nA = Enter\n");
            File.WriteAllText(ultra,"VPC1 Ультра\nmenu_key=121\nupscaler_mode=ultra quality\nresolution=1920x1080\nleft_stick_curve=quadratic\ncontroller_light_bar=off\nvrs_enabled=invalid\nLARP_RECORD_PRIORITY=1\n[bindings]\nB = R\n");
            string nativeHash=Patch.Hash(native),ultraHash=Patch.Hash(ultra);
            string initial=serializer.Serialize(new {paths=new {larpExe=stock,bindings=own,cacheDir="cache-test",dataDir="data-test"},launch=new {resolution="2560x1440",console="series-s",autoRuntimes=true,ultimateEdition=true,mfgUnlocker="local-only"},language="ru",activeProfile="Profile 1"});
            File.WriteAllText(settings,initial);
            var standaloneMenu=Path.Combine(standalone,"VodkaMenu.exe");
            string aMenu=Path.Combine(patch.Release,"VodkaMenu.exe");
            byte[] previous=File.ReadAllBytes(main);
            Func<bool> clean=()=>!Directory.Exists(Path.Combine(data,"backups"))
                && !Directory.EnumerateDirectories(data,"build-*").Any()
                && !Directory.EnumerateFiles(home,"*.pc-*",SearchOption.AllDirectories).Any();
            var appHash=Patch.Hash(Path.Combine(standalone,"vodka-launcher.exe"));
            string launcher=Path.Combine(standalone,"vodka-launcher.exe");
            byte[] stockApp=File.ReadAllBytes(launcher);
            string customHash=Patch.Hash(Path.Combine(bundle,"VodkaLauncher.exe"));
            Check(Patch.Found(standalone,true)&&Patch.Found(src,false),"recognized both folders");
            string newCore=Patch.Hash(Path.Combine(bundle,"vodka.exe"));
            string newMenu=Patch.Hash(Path.Combine(bundle,"VodkaMenu.exe"));
            Console.WriteLine(patch.Apply());
            Check(Patch.Hash(main)==newCore&&Patch.Hash(stock)==stockHash,"only Americas changed");
            Check(customHash!="-"&&appHash!=customHash&&Patch.Hash(launcher)==appHash&&!File.Exists(marker)&&File.ReadAllText(settings)==initial,"Americas alone never changes launcher or profiles");
            Check(Patch.Hash(aMenu)==newMenu&&File.ReadAllText(bind)==original,"Americas helper installed and original layout preserved");
            Check(clean(),"no persistent backups after Americas install");
            Check(patch.Apply().Contains("уже"),"repeat is idempotent");
            File.WriteAllText(shared,"MoveUp = Z\nPrompts = playstation\n");
            patch.Apply();
            Check(File.ReadAllText(shared).Contains("MoveUp = Z"),"repeat keeps changes to shared keyboard");
            File.WriteAllBytes(main,previous);
            Patch.ApplyAll(vodka,null,settings);
            Check(Patch.Hash(main)==hash&&Patch.Hash(stock)==newCore&&Patch.Hash(standaloneMenu)==newMenu,"only official VODKA changed");
            Check(Patch.Hash(launcher)==customHash&&Patch.MatchesRelease(standalone,true),"custom launcher installed and recognized");
            Check(Patch.Hash(shared)==Patch.Hash(own),"official keys have priority");
            var conf=serializer.Deserialize<Dictionary<string,object>>(File.ReadAllText(settings));
            var paths=(Dictionary<string,object>)conf["paths"];
            Check((string)paths["bindings"]==shared&&(string)paths["cacheDir"]=="cache-test"&&(string)paths["dataDir"]=="data-test"
                && (string)((Dictionary<string,object>)conf["launch"])["resolution"]=="2560x1440","paths and launch settings preserved");
            var profiles=(Dictionary<string,object>)conf["profiles"];
            var imported=(Dictionary<string,object>)profiles["Ультра"];
            var values=(Dictionary<string,object>)imported["settings"];
            var portable=(Dictionary<string,object>)imported["launch"];
            Check(File.Exists(marker)&&profiles.ContainsKey("Натив")&&profiles.ContainsKey("Ультра")&&(string)conf["activeProfile"]=="Profile 1","non-matching account keeps active profile and imports VPCs");
            Check(!portable.ContainsKey("mfgUnlocker")&&!portable.ContainsKey("autoRuntimes")&&!portable.ContainsKey("ultimateEdition")&&(string)portable["resolution"]=="2560x1440"
                &&(bool)((Dictionary<string,object>)conf["launch"])["ultimateEdition"],"portable tuning excludes local and DLC fields");
            Check(values.Count==2&&(string)values["upscaler_mode"]=="ultra quality"&&(string)values["left_stick_curve"]=="quadratic","only recognized settings and supported choices");
            Check(Patch.Hash(native)==nativeHash&&Patch.Hash(ultra)==ultraHash,"VPC files unchanged");
            Check(clean(),"no persistent backups after official install");
            File.WriteAllText(shared,"MoveUp = W\nPrompts = xbox\n");
            profiles.Remove("Ультра");
            File.WriteAllText(settings,serializer.Serialize(conf));
            string configHash=Patch.Hash(settings);
            Check(Patch.ApplyAll(vodka,null,settings).Contains("уже")&&File.ReadAllText(shared).Contains("xbox"),"launcher changes survive reapply");
            Check(Patch.Hash(settings)==configHash,"reapply does not resurrect removed profile or overwrite config");
            string metadata=Path.Combine(src,".launcher-source");
            string currentVersion=File.ReadAllText(metadata);
            File.WriteAllText(metadata,"tag=v0.9.1\nhead=b97d1a94dc5a3dd8f063efb51b03c734fbf9af59\nbuilt=b97d1a94dc5a3dd8f063efb51b03c734fbf9af59\n");
            Check(!Patch.MatchesRelease(src,false),"Americas 0.9.1 not selected");
            File.WriteAllBytes(stock,stockBytes);
            File.WriteAllBytes(launcher,stockApp);
            string existingHelper=Patch.Hash(aMenu);
            Patch.ApplyAll(vodka,patch,settings);
            Check(Patch.Hash(stock)==newCore&&Patch.Hash(main)==hash&&Patch.Hash(aMenu)==existingHelper,"official updated, Americas 0.9.1 untouched");
            bool skipped=false;
            try{patch.Apply();}catch(IOException){skipped=true;}
            Check(skipped&&Patch.Hash(main)==hash,"refuse old Americas even via CLI");
            File.WriteAllText(metadata,"head="+Patch.Revision+"\nbuilt=old\n");
            Check(!Patch.MatchesRelease(src,false),"downloaded but unbuilt version not selected");
            File.WriteAllText(metadata,currentVersion);
            Check(Patch.MatchesRelease(src,false),"Americas enabled after 0.9.2 build");
            File.WriteAllText(stock,"incompatible");
            bool refused=false;
            try{Patch.ApplyAll(vodka,patch,settings);}catch(IOException){refused=true;}
            Check(refused&&Patch.Hash(main)==hash,"different official release rejected before changes");
            File.WriteAllBytes(stock,stockBytes);
            File.WriteAllText(settings,initial);
            File.WriteAllBytes(launcher,stockApp);
            File.Delete(marker);
            File.WriteAllText(standaloneMenu,"old menu");
            File.Delete(aMenu);
            bool locked=false;
            using(var held=new FileStream(main,FileMode.Open,FileAccess.Read,FileShare.Read)){
                try{Patch.ApplyAll(vodka,patch,settings);}catch(IOException){locked=true;}
                catch(UnauthorizedAccessException){locked=true;}
            }
            Check(locked&&Patch.Hash(stock)==stockHash&&Patch.Hash(main)==hash&&File.ReadAllText(settings)==initial
                &&File.ReadAllText(shared).Contains("xbox"),"rollback both installs and keys on locked core");
            Check(Patch.Hash(launcher)==appHash&&!File.Exists(marker)&&Patch.Hash(native)==nativeHash&&Patch.Hash(ultra)==ultraHash,"rollback restores launcher and discards sync marker");
            Check(File.ReadAllText(standaloneMenu)=="old menu"&&!File.Exists(aMenu),"restored replaced menu and removed newly added menu");
            Check(clean(),"no disk backups or pending files after rollback");
            Patch.ApplyAll(vodka,patch,settings);
            Check(Patch.Hash(launcher)==customHash&&File.Exists(marker),"combined deployment includes custom launcher and marker");
            Check(Patch.Hash(stock)==newCore&&Patch.Hash(main)==newCore&&Patch.Hash(standaloneMenu)==newMenu&&Patch.Hash(aMenu)==newMenu,"combined installation");
            Check(clean(),"no disk backups or build folders after dual install");
            Check(Patch.ApplyAll(vodka,patch,settings).Contains("уже"),"repeat both");
            Check(clean(),"no leftovers on repeated install");

            string tree=Path.Combine(home,"future");
            foreach(var path in Patch.Paths(bundle)){
                var old=Patch.From(Path.Combine(bundle,"base"),path);
                if(File.Exists(old))Patch.Copy(old,Patch.From(tree,path));
            }
            string rel="crates/larp-hle/src/settings/menu/input.rs";
            string menu=Patch.From(tree,rel);
            File.AppendAllText(menu,"\n// Independent future change\n");
            foreach(var path in Patch.Paths(bundle))Patch.Merge(bundle,tree,path);
            Check(File.ReadAllText(menu).Contains("Independent future change")&&File.ReadAllText(menu).Contains("modern::poll"),"merged unrelated upstream change");
            File.WriteAllText(menu,"// incompatible replacement");
            bool stopped=false;
            try{Patch.Merge(bundle,tree,rel);}catch(IOException){stopped=true;}
            Check(stopped&&File.ReadAllText(menu)=="// incompatible replacement","conflict detected, no write");
            Check(Patch.Hash(main)==Patch.Hash(Path.Combine(bundle,"vodka.exe")),"original installation isolated from conflict");
            Console.WriteLine("Passed "+checks);return 0;
        }catch(Exception e){Console.Error.WriteLine(e);return 1;}
    }
}
