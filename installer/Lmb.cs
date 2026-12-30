using System;
using System.IO;
using System.Linq;
using System.IO.Compression;
using System.Reflection;
using System.Diagnostics;
using System.Collections.Generic;
internal sealed partial class Patch {
 internal const string LmbVersion="0.9.1";
 internal const string FullName="Vodka Patch 1.1.5 + LMB 0.9.1";
 static readonly string[] lmbNames={"larp-launcher.exe","tools/larp_runtime.dll","tools/larp_runtime_znver5.dll"};
 static readonly string[] originals={
 "22DA406D3A7934779545CA958ECBD1629ED62E6A6FE1B2EC9BC4BD47D9199B88",
 "329160E345C2B8D025B65918F0E7FD07BE59E6E6BE2550B690F10D418CC59810",
 "2AD6667C73839CA418AA9FF3979EDA1CB4AA4898279F741F925787A9824C5C7F"};
 const string ReleaseHash="5759F757B7F5FE8589598DC769A36FEA853330F0D6E73D792C13C726D294F4B4";
 const string HalHash="66B97A85D0C9A94BA7425BC1725D70452F388AB5F7B114B9E2599E7C243782BB";
 static readonly string[] expected=BuildHashes.Lmb;
 static bool CompatibleFile(int index,string digest){
   return digest==originals[index]||digest==expected[index];
 }
 internal static string FindLmb(){
   var list=new List<string>();
   foreach(var proc in Process.GetProcessesByName("larp-launcher")){try{list.Add(Path.GetDirectoryName(proc.MainModule.FileName));}catch(Exception){}finally{proc.Dispose();}}
   list.Add(Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"LarpMoreBetter"));
   foreach(var drive in DriveInfo.GetDrives().Where(d=>d.DriveType==DriveType.Fixed&&d.IsReady)){
      list.Add(Path.Combine(drive.RootDirectory.FullName,"Games","LarpMoreBetter"));
      list.Add(Path.Combine(drive.RootDirectory.FullName,"LarpMoreBetter"));
   }
   return list.FirstOrDefault(FitsLmb)??"";
 }
 internal static bool FoundLmb(string root){return !String.IsNullOrWhiteSpace(root)&&lmbNames.All(k=>File.Exists(From(root,k)));}
 internal static bool CurrentLmb(string root){
   try{return FoundLmb(root)&&lmbNames.Select((n,j)=>Hash(From(root,n))==expected[j]).All(s=>s);}
   catch(IOException){return false;}catch(UnauthorizedAccessException){return false;}
 }
 internal static bool FitsLmb(string root){
   try{
    if(!FoundLmb(root)||Hash(From(root,"release-manifest.json"))!=ReleaseHash||
       Hash(From(root,"tools/larp_hal.dll"))!=HalHash)return false;
    for(int i=0;i<3;i++){string digest=Hash(From(root,lmbNames[i]));if(!CompatibleFile(i,digest))return false;}
    return true;
   }catch(IOException){return false;}catch(UnauthorizedAccessException){return false;}
 }
 static void LmbClosed(string root){
   foreach(var n in new[]{"larp-launcher.exe","larp.exe","bin/larp.exe","tools/larp-convert.exe","tools/larp-baker.exe","tools/larp-shader-baker.exe"})foreach(var p in Process.GetProcessesByName(Path.GetFileNameWithoutExtension(n))){
     using(p){
      if(p.HasExited)continue;
      try{if(!String.Equals(p.MainModule.FileName,From(root,n),StringComparison.OrdinalIgnoreCase))continue;}catch(System.ComponentModel.Win32Exception){}
      throw new IOException("Закрой LMB Launcher и игру, затем повтори установку.");
     }
   }
 }
 static string Arg(string path){return "\""+Path.GetFullPath(path).TrimEnd('\\')+"\"";}
 static void StageLmb(string root,Transaction tx,string job,string source,string cfg){
    if(!FitsLmb(root))throw new IOException("Нужна стандартная сборка LMB 0.9.1 или эта версия патча.");
    LmbClosed(root);
    var key=From(root,"vp-import-v1.done");
    string old=Hash(From(root,"lmb.toml"));
    var files=Path.Combine(job,"lmb-stage");
    Directory.CreateDirectory(files);
    using(var stream=Assembly.GetExecutingAssembly().GetManifestResourceStream("Lmb"))
    using(var zip=new ZipArchive(stream,ZipArchiveMode.Read)){
       foreach(var e in zip.Entries){
         var f=From(files,e.FullName);
         Directory.CreateDirectory(Path.GetDirectoryName(f));e.ExtractToFile(f);
       }
    }
    for(int j=0;j<3;j++){
       string f=From(files,lmbNames[j]),dest=From(root,lmbNames[j]);
       if(Hash(f)!=expected[j])throw new IOException("Повреждён файл LMB в пакете.");
       var before=Hash(dest);if(!CompatibleFile(j,before))throw new IOException("Файлы LMB изменились.");
       tx.Add(dest,f,before);
    }
    tx.Add(From(root,"vp-licenses.txt"),From(files,"vp-licenses.txt"));
    if(File.Exists(key))return;
    var tool=From(files,"vpimport.exe");
    if(Hash(tool)!=expected[3])throw new IOException("Ошибка целостности модуля импорта.");
    string stage=Path.Combine(job,"migrated");
    Plain(From(root,"lmb.toml"));Plain(key);
    var start=new ProcessStartInfo(tool,Arg(root)+" "+Arg(source)+" "+Arg(cfg)+" "+Arg(stage)){
       WorkingDirectory=files,UseShellExecute=false,CreateNoWindow=true,WindowStyle=ProcessWindowStyle.Hidden,RedirectStandardError=true,StandardErrorEncoding=utf8};
    using(var pr=Process.Start(start)){
       var err=pr.StandardError.ReadToEndAsync();
       if(!pr.WaitForExit(60000)){pr.Kill();pr.WaitForExit();throw new IOException("Импорт не завершился за минуту.");}
       if(pr.ExitCode!=0)throw new IOException("Импорт LMB отменён. "+err.Result);
    }
    var folder=From(stage,"presets");
    if(Directory.Exists(folder))foreach(var p in Directory.GetFiles(folder,"vp-*.toml")){
       tx.Add(From(root,"presets/"+Path.GetFileName(p)),p,"-");
    }
    tx.Add(From(root,"lmb.toml"),From(stage,"lmb.toml"),old);
    tx.Add(From(root,"vp-import.txt"),From(stage,"vp-import.txt"),"-");
    var marker=From(files,"done.txt");File.WriteAllText(marker,FullName,utf8);tx.Add(key,marker,"-");
    LmbClosed(root);
 }
 internal static string LmbOnly(string path,string source,string config,string working){
    string job=Path.Combine(working,"lmb-"+Guid.NewGuid().ToString("N"));
    Directory.CreateDirectory(job);
    try{
       var t=new Transaction();StageLmb(path,t,job,source,config);
       return t.Commit()?"Патч LMB установлен. Открой LMB Launcher и пройди Native Setup → Prepare to Play.":"Патч LMB уже установлен. Настройки сохранены.";
    }finally{
       if(Path.GetDirectoryName(Path.GetFullPath(job))==Path.GetFullPath(working).TrimEnd('\\')&&(File.GetAttributes(job)&FileAttributes.ReparsePoint)==0){
          try{Directory.Delete(job,true);}catch(IOException){}catch(UnauthorizedAccessException){}
       }
    }
 }
}
