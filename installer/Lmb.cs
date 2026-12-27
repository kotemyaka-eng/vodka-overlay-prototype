using System;
using System.IO;
using System.Linq;
using System.IO.Compression;
using System.Reflection;
using System.Diagnostics;
using System.Collections.Generic;
internal sealed partial class Patch {
 internal const string LmbVersion="0.8.1";
 internal const string FullName="Vodka Patch 1.1.2.1 + LMB 0.8.1";
 static readonly string[] lmbNames={"larp-launcher.exe","bin/larp.exe","bin/larp-znver5.exe"};
 static readonly string[] originals={
 "1EC50381AFCFE71178A49CF4D50EA440FB8C2D2CC5729ED33F763C30F5AFD866",
 "B5C223483973CADF346830588501BDA7D236E008AA8FBC70B55DB7EA39EFDA3D",
 "CDE07A26FA27976267251D26699509898ADB6DCDCD6EA228AFF314637F8909B7"};
 static readonly string[] expected=BuildHashes.Lmb;
 static readonly string[] Previous112={"FB42B594CAC9F34D191C314B8305E7232D0665D463C12F454D57CADDA9422765","AFD2AA5676D70F705505124E5DBD7B6B13547B973A25F0B21ED75C5039000920","821EBB3B2DDD1572653D9B3D56B931BF6CA4C7860CEC3AC13AD44AFFE3159134"};
 static readonly string[] Previous26={"18606D58C28DBA9E4779222D6A33839AE7276C96DB098CF58567FAD2045B2FC9","58E7B31173097D06A99B21AF811989C22BAF7865F401681A067A48DEAC0F3D9D","05AE531EFDA7B661C23435187D6FC071A9EA4065CED326731DCB95B75D4274A1"};
 static readonly string[] Previous25={"6E4ECF5163497183E61452B694EA0362B024F21DC08EEFB5B7B9E30C8EE2CB78","F610B5D99ABEE035543444D5C5C7AA1C86A7176FA54969115B93526905CB16F0","3766858CE7D141D335CB7A5317641B3805CA2EE319CB563AFFDA006E23497AC5"};
 static readonly string[] Previous24={"246673C1FD464C98CF5E26E1FA2EB8C661E9AA5DA53B903C3FD6CE949B12EB5C","B2658CA74175BC09F77A81947A18FE9D250A552E2C81C59C3682B69FEB20B92F","ED4CCFF2BBA2C8A5F4E0DCFDA9CDCCD301D5D290694167482907B17620043FDE"};
 // Both local and public builds of 0.9.2.3 use the same pair of runners.
 static readonly string[] Previous23={"28F6D204508D6D73D2A12C48B1CF82FED6648491E0C6F07F7442E26DCD94C95F","BC8811E9BF7821BC73660701F4CC0ED805457157891FAEEB2F7F4A2219BA5F20","B43B47BD50339614EF190B94431A6D5B634D96D8D8B7E1A0981545AF8977F9BE"};
 const string Public23="41FC5B6BAD968C99603A9FE62BD88C74F0FB30440540CF4E16DA486BF2A6E0F1";
 static readonly string[] Previous22={"BD42BC2CCBFBAF6CACF641B610FAAB004BD4B7C8C0E0D912776321C957064B41","88E8BCEE2C01D43958A9ED8A90A64E9C0486BC5E9929D14F94DF70648BF6943D","46E7E96413AFA6BD3FB0827C823D6D5A4F641FB960A23848D0CD1E271B7CB62A"};
 const string PreviousLauncher="0F73EFDD8B6FA021994EE92E184BEC78F9E119EB13D60BC7BF99CD609E82AC70";
 static bool CompatibleFile(int index,string digest){
   return digest==originals[index]||digest==expected[index]||digest==Previous112[index]||digest==Previous26[index]||digest==Previous25[index]||digest==Previous24[index]||digest==Previous23[index]||(index==0&&digest==Public23)||digest==Previous22[index]||(index==0&&digest==PreviousLauncher);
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
