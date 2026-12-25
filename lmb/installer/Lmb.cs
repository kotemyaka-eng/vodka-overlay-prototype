using System;
using System.IO;
using System.Linq;
using System.IO.Compression;
using System.Reflection;
using System.Diagnostics;
using System.Collections.Generic;
internal sealed partial class Patch {
 internal const string LmbVersion="0.8.1";
 internal const string FullName="Vodka Patch 0.9.2.3 + LMB 0.8.1";
 static readonly string[] lmbNames={"larp-launcher.exe","bin/larp.exe","bin/larp-znver5.exe"};
 static readonly string[] originals={
 "1EC50381AFCFE71178A49CF4D50EA440FB8C2D2CC5729ED33F763C30F5AFD866",
 "B5C223483973CADF346830588501BDA7D236E008AA8FBC70B55DB7EA39EFDA3D",
 "CDE07A26FA27976267251D26699509898ADB6DCDCD6EA228AFF314637F8909B7"};
 static readonly string[] expected=BuildHashes.Lmb;
 // Specifically verified 0.9.2.2 and 0.9.2.1 installations may upgrade in place.
 static readonly string[] Previous22={"BD42BC2CCBFBAF6CACF641B610FAAB004BD4B7C8C0E0D912776321C957064B41","88E8BCEE2C01D43958A9ED8A90A64E9C0486BC5E9929D14F94DF70648BF6943D","46E7E96413AFA6BD3FB0827C823D6D5A4F641FB960A23848D0CD1E271B7CB62A"};
 const string Local23="28F6D204508D6D73D2A12C48B1CF82FED6648491E0C6F07F7442E26DCD94C95F";
 const string PreviousLauncher="0F73EFDD8B6FA021994EE92E184BEC78F9E119EB13D60BC7BF99CD609E82AC70";
 static bool CompatibleFile(int index,string digest){
   return digest==originals[index]||digest==expected[index]||digest==Previous22[index]||(index==0&&(digest==PreviousLauncher||digest==Local23));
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
 internal static bool FitsLmb(string root){
   try{
    if(!FoundLmb(root)||Hash(From(root,"bin/version.json"))!="4D7FFC1F930FB20C7A5B43EF2C8C3F3D70F5E8553400D09C58D95A4F0BD6F254"||File.Exists(From(root,"launcher-manifest.json")))return false;
    for(int i=0;i<3;i++){string digest=Hash(From(root,lmbNames[i]));if(!CompatibleFile(i,digest))return false;}
    return true;
   }catch(IOException){return false;}catch(UnauthorizedAccessException){return false;}
 }
 static void LmbClosed(string root){
   foreach(var n in lmbNames)foreach(var p in Process.GetProcessesByName(Path.GetFileNameWithoutExtension(n))){
     using(p){
      if(p.HasExited)continue;
      try{if(!String.Equals(p.MainModule.FileName,From(root,n),StringComparison.OrdinalIgnoreCase))continue;}catch(System.ComponentModel.Win32Exception){}
      throw new IOException("Закрой LMB Launcher и игру, затем повтори установку.");
     }
   }
 }
 static string Arg(string path){return "\""+Path.GetFullPath(path).TrimEnd('\\')+"\"";}
 static void StageLmb(string root,Transaction tx,string job,string source,string cfg){
    if(!FitsLmb(root))throw new IOException("Нужна стандартная сборка LMB 0.8.1 или эта версия патча.");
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
       return t.Commit()?"Патч LMB установлен. Открой LMB Launcher. Отчёт о переносе — vp-import.txt.":"Патч LMB уже установлен. Настройки сохранены.";
    }finally{
       if(Path.GetDirectoryName(Path.GetFullPath(job))==Path.GetFullPath(working).TrimEnd('\\')&&(File.GetAttributes(job)&FileAttributes.ReparsePoint)==0){
          try{Directory.Delete(job,true);}catch(IOException){}catch(UnauthorizedAccessException){}
       }
    }
 }
}
