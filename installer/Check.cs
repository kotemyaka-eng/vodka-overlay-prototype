using System;
using System.IO;
using System.Linq;
using System.Reflection;
using System.IO.Compression;
internal sealed partial class Patch{
 static void Test(bool value,string label){if(!value)throw new IOException("FAIL "+label);Console.WriteLine("OK "+label);}
 static int Main(string[] args){try{return RunChecks(args);}catch(Exception e){Console.Error.WriteLine(e);return 1;}}
 static int RunChecks(string[] args){
   string package=Path.GetFullPath(args[0]);
   string test=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"Test-"+Guid.NewGuid().ToString("N"));
   Directory.CreateDirectory(test);
   try{
     var asm=Assembly.Load(File.ReadAllBytes(package));
     Test(asm.GetManifestResourceNames().OrderBy(x=>x).SequenceEqual(new[]{"Continued","Lmb"}),"exactly 2 installer payloads");
     foreach(var n in new[]{"Lmb","Continued"}){
       using(var input=asm.GetManifestResourceStream(n))
       using(var own=Assembly.GetExecutingAssembly().GetManifestResourceStream(n))
       using(var sha=System.Security.Cryptography.SHA256.Create()){
         Test(sha.ComputeHash(input).SequenceEqual(sha.ComputeHash(own)),"installer resource "+n);
       }
     }
     string stage=From(test,"stage.txt"),user=From(test,"new.txt");
     Write(stage,"original");Write(user,"player");
     bool refused=false;
     try{ReplaceFile(stage,user,"-",Hash(stage));}catch(IOException){refused=true;}
     Test(refused&&Read(user)=="player","new user file protected");
     refused=false;
     var prior=Hash(stage);Write(stage,"changed");
     try{ReplaceFile(stage,user,Hash(user),prior);}catch(IOException){refused=true;}
     Test(refused&&Read(user)=="player","changed staged file rejected");
     CheckContinued(test,args[4],args[2],args[3]);
     var mock=Path.Combine(test,"LMB");
     var origin=Path.GetFullPath(args[1]);
     var source=Path.GetFullPath(args[2]);
     var config=Path.GetFullPath(args[3]);
     var originalHash=Hash(From(origin,"lmb.toml"));
     foreach(var name in lmbNames.Concat(new[]{"release-manifest.json","tools/larp_hal.dll","lmb.toml"}))Copy(From(origin,name),From(mock,name));
     Test(FitsLmb(mock),"LMB 0.9.1 detected using release-manifest");
     var exe=From(mock,"tools/larp_runtime_znver5.dll");
     var manifest=From(mock,"release-manifest.json");
     string good=Hash(manifest);
     File.AppendAllText(manifest,"corrupt");
     Test(!FitsLmb(mock),"LMB unexpected manifest rejected");
     Copy(From(origin,"release-manifest.json"),manifest);
     Write(From(mock,"bin/version.json"),"{\"version\":\"0.8.1\"}");
     Test(FitsLmb(mock),"stale bin/version.json ignored");
     string[] untouched={"larp.exe","larp_runtime.dll","larp-manifest.json","packs/fixture.txp","bin/larp.exe","bin/larp-znver5.exe"};
     foreach(var n in untouched)Write(From(mock,n),"user file");
     var before=lmbNames.Select(n=>Hash(From(mock,n))).ToArray();
     var job=From(test,"job");Directory.CreateDirectory(job);
     var iniPath=From(mock,"lmb.toml");
     File.AppendAllText(iniPath,"\n# test-only rollback check\n");
     var initialTestHash=Hash(iniPath);
     var tx=new Transaction();
     StageLmb(mock,tx,job,source,config);
     // Force a different input for the simulated first migration so lmb.toml requires replacement.
     bool failed=false;
     using(var held=new FileStream(From(mock,"lmb.toml"),FileMode.Open,FileAccess.Read,FileShare.Read)){
       try{tx.Commit();}catch(IOException){failed=true;}catch(UnauthorizedAccessException){failed=true;}
     }
     Test(failed&&lmbNames.Select((n,j)=>Hash(From(mock,n))==before[j]).All(k=>k)&&Hash(iniPath)==initialTestHash,"rollback with locked settings");
     Test(!File.Exists(From(mock,"vp-import-v1.done")),"no marker after rollback");
     if(File.Exists(From(origin,"vp-import-v1.done"))){
       var update=Path.Combine(test,"update");
       foreach(var name in lmbNames.Concat(new[]{"release-manifest.json","tools/larp_hal.dll","lmb.toml","vp-import-v1.done"})) Copy(From(origin,name),From(update,name));
       var personal=Directory.GetFiles(From(origin,"presets"),"vp-*.toml");
       foreach(var f in personal)Copy(f,From(update,"presets/"+Path.GetFileName(f)));
       var saveSentinel=From(update,"data/7952987A/saves/fixture/slot/manifest");
       Directory.CreateDirectory(Path.GetDirectoryName(saveSentinel));
       File.WriteAllText(saveSentinel,"save sentinel",utf8);
       var oldSave=Hash(saveSentinel);
       var achState=From(update,"data/7952987A/achievements.json");
       File.WriteAllText(achState,"{}",utf8);
       var oldAch=Hash(achState);
       var modelFile=From(update,"bin/dlssnr/fp8/nvngx_dlssnr.dll");
       Directory.CreateDirectory(Path.GetDirectoryName(modelFile));
       File.WriteAllText(modelFile,"local model sentinel",utf8);
       var oldModel=Hash(modelFile);
       var savedTheme=From(update,"vp-theme.txt");
       File.WriteAllText(savedTheme,"accent=#5ADBB2\n",utf8);
       LmbOnly(update,source,config,test);
       Test(before.SequenceEqual(originals)||before.SequenceEqual(expected.Take(3)),"recognized stock or patched LMB");
       if(before.SequenceEqual(expected.Take(3)))
          Test(CurrentLmb(update)&&lmbNames.Select((n,j)=>Hash(From(update,n))==before[j]).All(k=>k),"unchanged LMB 0.9.1 payload");
       Test(Hash(modelFile)==oldModel,"local DLSS 5 model preserved");
       Test(Hash(saveSentinel)==oldSave&&Hash(achState)==oldAch,"save and achievements sentinel unchanged");
       Test(File.ReadAllText(savedTheme)=="accent=#5ADBB2\n","custom theme retained");

       Test(Hash(From(update,"larp-launcher.exe"))==expected[0]&&FitsLmb(update),"LMB launch upgrade with existing profiles");
       Test(Hash(From(update,"lmb.toml"))==originalHash&&personal.Length==4&&personal.All(f=>Hash(f)==Hash(From(update,"presets/"+Path.GetFileName(f)))),"all four preset files and current settings unchanged");
       Test(Hash(From(update,lmbNames[1]))==expected[1]&&Hash(From(update,lmbNames[2]))==expected[2],"both theme-aware engines installed");
     }
     LmbOnly(mock,source,config,test);
     Test(!File.Exists(From(mock,"vp-theme.txt")),"fresh install uses Graphite by default");
     Test(FitsLmb(mock)&&lmbNames.Select((n,j)=>Hash(From(mock,n))==expected[j]).All(k=>k),"verified both CPUs and launcher");
     var ini=From(mock,"lmb.toml");var text=File.ReadAllText(ini);
     Test(text.Contains("vp_profile = \"Ультра_DLSS_5\"")&&text.Contains("fg_multiplier = \"3x\"")&&text.Contains("dlss_nr_intensity = 100")&&text.Contains("upscaler_mode = \"ultra-quality\""),"active profile + DLSS and FG");
     Test(text.Contains("sprint = \"SHIFT\"")&&text.Contains("jump = \"SPACE, X\"")&&text.Contains("reload = \"R\"")&&text.Contains("crouch = \"CTRL\"")&&text.Contains("confirm = \"ENTER\""),"keyboard and mouse");
     Test(Directory.GetFiles(From(mock,"presets"),"vp-*.toml").Length==4,"four local profiles");
     foreach(string name in new[]{"Натив_1","Ультра","Ультра Плюс PS5 Pro","Ультра_DLSS_5"})Test(File.Exists(From(mock,"presets/vp-"+name+".toml")),name);
     File.AppendAllText(ini,"\n# changed by user\n");
     string changed=Hash(ini);
     Test(LmbOnly(mock,source,config,test).Contains("уже")&&Hash(ini)==changed,"repeat installation preserves edits");
     Test(untouched.All(n=>Read(From(mock,n))=="user file"),"native output, game files, old EXEs and TXP packs untouched");
     Test(Hash(manifest)==good&&Hash(From(mock,"tools/larp_hal.dll"))==HalHash,"official manifest and HAL unchanged");
     File.AppendAllText(exe,"different");
     Test(!FitsLmb(mock),"unknown build rejected");
     Test(!Directory.GetFiles(mock,"*.old",SearchOption.AllDirectories).Any()&&!Directory.GetFiles(mock,"*.bak",SearchOption.AllDirectories).Any()&&!Directory.GetDirectories(test,"lmb-*").Any(),"no permanent rollback copies");
     Test(Hash(From(origin,"lmb.toml"))==originalHash,"original settings unchanged");
     var dualjob=From(test,"dual");
     var pair=new Transaction();
     var fresh=From(test,"pair-continued");
     foreach(var f in cn.Concat(nativeFiles))if(File.Exists(From(args[4],f)))Copy(From(args[4],f),From(fresh,f));
     var duo=From(test,"pair-lmb");
     foreach(var f in lmbNames.Concat(new[]{"release-manifest.json","tools/larp_hal.dll","lmb.toml","vp-import-v1.done"}))Copy(From(origin,f),From(duo,f));
     var previousNative=Hash(From(fresh,cn[3]));
     var keep=Hash(From(fresh,cn[0]));
     var lmbKeep=Hash(From(duo,lmbNames[0]));
     var current=From(test,"isolated/launcher-config.json");
     StageC(fresh,pair,dualjob,source,config,From(test,"new-vpc"),current);
     var heldNotice=From(duo,"vp-licenses.txt");
     Write(heldNotice,"prior licences");
     StageLmb(duo,pair,dualjob,source,config);
     failed=false;
     using(var held=new FileStream(heldNotice,FileMode.Open,FileAccess.Read,FileShare.Read)){
       try{pair.Commit();}catch(IOException){failed=true;}catch(UnauthorizedAccessException){failed=true;}
     }
     Test(failed&&Hash(From(fresh,cn[0]))==keep&&Hash(From(duo,lmbNames[0]))==lmbKeep,"dual rollback on LMB lock");
     Test(Hash(From(fresh,cn[3]))==previousNative&&Read(heldNotice)=="prior licences","native DLL rolled back across both installations");
     Test(pair.Commit()&&FitsLmb(duo)&&FitsC(fresh),"both targets in one transaction");
     Test(Hash(From(duo,"lmb.toml"))==originalHash,"dual install does not rewrite user settings");
     Test(File.Exists(From(fresh,"vp-continued-licenses.txt")),"Continued notices installed");
     return 0;
   }finally{
     if(Path.GetDirectoryName(test)==AppDomain.CurrentDomain.BaseDirectory.TrimEnd('\\')&&Path.GetFileName(test).StartsWith("Test-")&&(File.GetAttributes(test)&FileAttributes.ReparsePoint)==0)Directory.Delete(test,true);
   }
 }
}
