using System;
using System.IO;
using System.Linq;
using System.Collections.Generic;
internal sealed partial class Patch {
 static void CheckContinued(string test,string install,string original,string shared){
    Test(!KnownC(3,"8DBC2AC91141BEB33E0F8234ED8D6C624A7A3B359BCDA7DA836B15F9DD74567C"),"old Native DLL rejected");
    Test(KnownC(2,Menu114),"previous F10 accepted");
    Test(FitsC(install),"Continued 1.1.5 supported hashes");
    var retired=From(test,"retired");
    Write(From(retired,"vodka.exe"),"ignored");
    Write(From(retired,"vodka-launcher.exe"),"ignored");
    Test(!FitsC(retired)&&!FitsLmb(retired),"VODKA 0.9.2 never treated as Continued");
    var mock=From(test,"test-continued");
    var job=From(test,"c-job");
    var src=From(test,"old-vpc");
    var dst=From(test,"new-vpc");
    var cfg=From(test,"common/launcher-config.json");
    var target=From(test,"isolated/launcher-config.json");
    var title=From(test,"test-data/7952987A");
    foreach(var n in cn.Take(2))Copy(From(install,n),From(mock,n));
    Test(!FitsC(mock),"incomplete Native package rejected");
    foreach(var n in nativeFiles.Concat(new[]{cn[3]}))Copy(From(install,n),From(mock,n));
    Test(FitsC(mock),"clean install without prior menu");
    File.AppendAllText(From(mock,cn[3]),"unknown");
    Test(!FitsC(mock),"unknown Native DLL rejected");
    Copy(From(install,cn[3]),From(mock,cn[3]));
    if(File.Exists(From(install,cn[2])))Copy(From(install,cn[2]),From(mock,cn[2]));
    Test(FitsC(mock),"updated runner alongside old F10");
    var other=From(mock,"launcher-config.json");
    Write(other,"{}");
    var before=Hash(shared);
    var root=json.Deserialize<Dictionary<string,object>>(Read(shared));
    var paths=PathsOf(root);
    paths["dataDir"]=From(test,"test-data");
    paths["bindings"]=From(src,"bindings.ini");
    paths["larpExe"]=From(test,"original/vodka.exe");
    Write(cfg,json.Serialize(root));
    string was=Hash(cfg);
    var ini=From(title,"settings.ini");
    var selected=From(title,"settings-continued.ini");
    Write(ini,"frame_rate=60\n");
    Write(From(src,"bindings.ini"),"jump=SPACE\n");
    Write(From(src,"ui.ini"),"accent=orange\n");
    foreach(var p in Directory.GetFiles(From(original,"presets"),"p-*.vpc"))
       Copy(p,From(src,"presets/"+Path.GetFileName(p)));
    Write(From(src,"presets/p-deleted.vpc"),"VPC1 Deleted\n");
    Write(From(mock,"dlss/nvngx_dlssnr.dll"),"keep");
    var previous=cn.Select(n=>Hash(From(mock,n))).ToArray();
    var locked=From(mock,"vp-continued-licenses.txt");
    Write(locked,"old notice");
    var rollback=new Transaction();
    StageC(mock,rollback,job,src,cfg,dst,target);
    bool failed=false;
    using(var file=new FileStream(locked,FileMode.Open,FileAccess.Read,FileShare.Read)){
       try{rollback.Commit();}catch(IOException){failed=true;}catch(UnauthorizedAccessException){failed=true;}
    }
    Test(failed&&Hash(From(mock,cn[0]))==previous[0]&&Read(locked)=="old notice"&&!File.Exists(target),"Continued locked notice rolls back launcher");
    Test(Hash(From(mock,cn[3]))==previous[3],"restored Native DLL on failure");
    var tx=new Transaction();
    StageC(mock,tx,From(test,"c-job2"),src,cfg,dst,target);
    Test(tx.Commit()&&FitsC(mock)&&cn.Select((n,j)=>Hash(From(mock,n))==CHashes.Files[j]).All(f=>f),"Continued install and hashes");
    Test(previous[0]==origC[0]&&previous[1]==origC[1]&&previous[0]!=CHashes.Files[0]&&previous[1]!=CHashes.Files[1],"1.1.5 launcher and Legacy runtime upgraded");
    Test(previous[3]==origC[3]&&previous[3]!=CHashes.Files[3]&&Hash(From(mock,cn[3]))==CHashes.Files[3],"Native DLL updated");
    Test(nativeFiles.Select((n,j)=>Hash(From(mock,n))==nativeHashes[j]).All(ok=>ok),"official Native helpers preserved");
    var doc=json.Deserialize<Dictionary<string,object>>(Read(target));
    Test(Value(doc,"activeProfile")=="Ультра_DLSS_5"&&((Dictionary<string,object>)doc["profiles"]).Count==3,"1 active and 3 saved launcher profiles");
    Test(Directory.GetFiles(From(dst,"presets"),"p-*.vpc").Length==4&&Read(From(dst,"presets/selected.txt"))=="Ультра_DLSS_5","4 F10 profiles, no stale preset");
    Test(Value(PathsOf(doc),"larpExe")==From(mock,cn[1])&&Value(PathsOf(doc),"bindings")==From(dst,"bindings.ini")&&File.Exists(From(dst,"sync-v1.enabled")),"Continued runner and bindings isolated");
    Test(Hash(ini)==Hash(selected)&&Read(From(mock,"dlss/nvngx_dlssnr.dll"))=="keep","INI seed preserves existing model");
    Write(selected,"frame_rate=25\n");
    Write(From(dst,"bindings.ini"),"jump=J\n");
    Write(From(dst,"presets/selected.txt"),"Test");
    var again=new Transaction();
    StageC(mock,again,From(test,"c-job3"),src,cfg,dst,target);
    Test(!again.Commit()&&Read(selected)=="frame_rate=25\n"&&Read(From(dst,"bindings.ini"))=="jump=J\n"&&Read(From(dst,"presets/selected.txt"))=="Test","reinstall respects user edits");
    Test(Read(ini)=="frame_rate=60\n"&&was==Hash(cfg)&&before==Hash(shared)&&Read(From(src,"bindings.ini"))=="jump=SPACE\n","legacy settings unchanged");
    File.AppendAllText(From(mock,cn[1]),"unknown");
    Test(!FitsC(mock),"Continued unknown build rejected");
 }
}
