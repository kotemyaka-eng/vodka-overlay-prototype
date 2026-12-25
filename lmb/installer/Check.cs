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
     var data=Path.Combine(test,"source");
     Unpack(data);
     Test(File.Exists(Path.Combine(data,"VodkaMenu.exe"))&&File.Exists(Path.Combine(data,"VodkaLauncher.exe"))&&File.Exists(Path.Combine(data,"vodka.exe")),"Vodka + Americas payload and manifest");
     if(args.Length>4 && Directory.Exists(args[4])){
       Test(MatchesRelease(args[4],true),"current Vodka detected");
       foreach(var pair in new[]{new[]{"VodkaLauncher.exe","vodka-launcher.exe"},new[]{"vodka.exe","vodka.exe"},new[]{"VodkaMenu.exe","VodkaMenu.exe"}})
         Test(Hash(From(data,pair[0]))==Hash(From(args[4],pair[1])),"official installed version matches "+pair[0]);
     }
     if(args.Length>5&&Directory.Exists(args[5]))Test(!MatchesRelease(args[5],false),"Americas legacy 0.7.5 skipped");
     var asm=Assembly.Load(File.ReadAllBytes(package));
     foreach(var n in new[]{"Lmb","Payload"}){
       using(var input=asm.GetManifestResourceStream(n))
       using(var own=Assembly.GetExecutingAssembly().GetManifestResourceStream(n))
       using(var sha=System.Security.Cryptography.SHA256.Create()){
         Test(sha.ComputeHash(input).SequenceEqual(sha.ComputeHash(own)),"installer resource "+n);
       }
     }
     var mock=Path.Combine(test,"LMB");
     var origin=Path.GetFullPath(args[1]);
     var source=Path.GetFullPath(args[2]);
     var config=Path.GetFullPath(args[3]);
     var originalHash=Hash(From(origin,"lmb.toml"));
     foreach(var name in lmbNames.Concat(new[]{"bin/version.json","lmb.toml"}))Copy(From(origin,name),From(mock,name));
     Test(FitsLmb(mock),"LMB 0.8.1 detected");
     var exe=From(mock,"bin/larp-znver5.exe");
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
     if(before[0]==PreviousLauncher||before[0]==Previous22[0]||before[0]==Local23){
       var update=Path.Combine(test,"update");
       foreach(var name in lmbNames.Concat(new[]{"bin/version.json","lmb.toml","vp-import-v1.done"})) Copy(From(origin,name),From(update,name));
       var personal=Directory.GetFiles(From(origin,"presets"),"vp-*.toml");
       foreach(var f in personal)Copy(f,From(update,"presets/"+Path.GetFileName(f)));
       var savedTheme=From(update,"vp-theme.txt");
       File.WriteAllText(savedTheme,"accent=#5ADBB2\n",utf8);
       LmbOnly(update,source,config,test);
       Test(File.ReadAllText(savedTheme)=="accent=#5ADBB2\n","custom theme retained");

       Test(Hash(From(update,"larp-launcher.exe"))==expected[0]&&FitsLmb(update),"upgrade from "+(before[0]==Local23?"local 0.9.2.3":before[0]==Previous22[0]?"0.9.2.2":"0.9.2.1"));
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
     File.AppendAllText(exe,"different");
     Test(!FitsLmb(mock),"unknown build rejected");
     Test(!Directory.GetFiles(mock,"*.old",SearchOption.AllDirectories).Any()&&!Directory.GetFiles(mock,"*.bak",SearchOption.AllDirectories).Any()&&!Directory.GetDirectories(test,"lmb-*").Any(),"no permanent rollback copies");
     Test(Hash(From(origin,"lmb.toml"))==originalHash,"original settings unchanged");
     return 0;
   }finally{
     if(Path.GetDirectoryName(test)==AppDomain.CurrentDomain.BaseDirectory.TrimEnd('\\')&&Path.GetFileName(test).StartsWith("Test-")&&(File.GetAttributes(test)&FileAttributes.ReparsePoint)==0)Directory.Delete(test,true);
   }
 }
}
