using System;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Diagnostics;
using System.Reflection;
using System.Collections.Generic;

internal sealed partial class Patch {
 internal const string CVersion="1.1.2";
 static string CData {get{return Path.Combine(Local,"VodkaPC-Continued");}}
 static readonly string CConfig=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData),"app.skuza.vodka.continued","launcher-config.json");
 static readonly string[] cn={"vodka-continued-launcher.exe","vodka-continued.exe","VodkaMenu.exe"};
 static readonly string[] origC={"DA7C46D93C485E8F0F4080C439426A383100EB3B8CF6E2E9313FE8BCAB9EAD7E","1CEA9E15CF47E930297E5386FAB7E66AAC7677A175269CD1683990597D12654F","-"};
 const string PreviousCLauncher="E86CA00574E847AF7D56042247CBC3AE29F2A4EB66A2289C6C4AC5DB2A05986C";
 const string PreviousMenu="08433AF1EC734334F650CF0A0465691AF627455219D4A10EB2A709DF87397EC0";
 static bool KnownC(int n,string digest){
   return (n==0&&digest==PreviousCLauncher) || digest==origC[n] || digest==CHashes.Files[n] || (n==2&&digest==PreviousMenu);
 }
 static string ConfigRoot(string cfg){
    try{
       string file=Value(PathsOf(json.Deserialize<Dictionary<string,object>>(Read(cfg))),"larpExe");
       if(Path.IsPathRooted(file))return Path.GetDirectoryName(file);
    }catch(Exception){}
    return "";
 }
 internal static bool FoundC(string dir){
    return !String.IsNullOrWhiteSpace(dir)&&File.Exists(From(dir,cn[0]))&&File.Exists(From(dir,cn[1]));
 }
 internal static bool FitsC(string dir){
    try{
       if(!FoundC(dir))return false;
       for(int n=0;n<cn.Length;n++){
          string f=From(dir,cn[n]);Plain(f);
          var digest=Hash(f);
          if(!KnownC(n,digest))return false;
       }
       return true;
    }catch(IOException){return false;}catch(UnauthorizedAccessException){return false;}
 }
 internal static string FindC(){
    var paths=new List<string>{ConfigRoot(CConfig),ConfigRoot(StandardConfig),AppDomain.CurrentDomain.BaseDirectory};
    foreach(var p in Process.GetProcessesByName("vodka-continued-launcher"))using(p){
       try{paths.Add(Path.GetDirectoryName(p.MainModule.FileName));}catch(Exception){}
    }
    foreach(var drive in DriveInfo.GetDrives().Where(d=>d.DriveType==DriveType.Fixed&&d.IsReady)){
       foreach(var name in new[]{"vodka-continued","Vodka Continued"})
          paths.Add(Path.Combine(drive.RootDirectory.FullName,"Games",name));
    }
    return paths.FirstOrDefault(FitsC)??paths.FirstOrDefault(FoundC)??"";
 }
 static void CClosed(string root){
    foreach(var n in cn)foreach(var p in Process.GetProcessesByName(Path.GetFileNameWithoutExtension(n)))using(p){
       if(p.HasExited)continue;
       try{if(!String.Equals(p.MainModule.FileName,From(root,n),StringComparison.OrdinalIgnoreCase))continue;}
       catch(System.ComponentModel.Win32Exception){}
       throw new IOException("Закрой Vodka Continued и игру, затем повтори установку.");
    }
 }
 static void Seed(string src,string dest,Transaction tx){
    if(!File.Exists(src)||File.Exists(dest))return;
    Plain(src);tx.Add(dest,src,"-");
 }
 static void StageC(string root,Transaction tx,string job,string source,string cfg,string data,string dst){
    if(!FitsC(root))throw new IOException("Нужна Vodka Continued "+CVersion+". Файлы не изменены.");
    CClosed(root);
    var stage=From(job,"continued");
    Directory.CreateDirectory(stage);
    using(var stream=Assembly.GetExecutingAssembly().GetManifestResourceStream("Continued"))
    using(var zip=new ZipArchive(stream,ZipArchiveMode.Read)){
       for(int n=0;n<cn.Length;n++){
          var f=From(stage,cn[n]);
          zip.GetEntry(cn[n]).ExtractToFile(f);
          if(Hash(f)!=CHashes.Files[n])throw new IOException("Повреждён пакет Continued.");
          var dest=From(root,cn[n]);var was=Hash(dest);
          if(!KnownC(n,was))throw new IOException("Continued обновилась во время установки.");
          tx.Add(dest,f,was);
       }
       var license=From(stage,"vp-continued-licenses.txt");
       zip.GetEntry("vp-continued-licenses.txt").ExtractToFile(license);
       if(Hash(license)!=CHashes.Files[4])throw new IOException("Повреждены лицензии Continued.");
       tx.Add(From(root,"vp-continued-licenses.txt"),license);
       var keys=From(stage,"profile.ini");
       zip.GetEntry("profile.ini").ExtractToFile(keys);
       if(Hash(keys)!=CHashes.Files[3])throw new IOException("Повреждена раскладка Continued.");
    }
    var marker=From(data,"sync-v1.enabled");
    bool fresh=!File.Exists(marker);
    var keyFile=From(data,"bindings.ini");
    string configSource=File.Exists(dst)?dst:File.Exists(cfg)?cfg:From(root,"launcher-config.json");
    if(!File.Exists(configSource))throw new IOException("Сначала укажи игру в штатном лаунчере Continued и закрой его.");
    Plain(configSource);
    var original=Hash(configSource);
    var doc=json.Deserialize<Dictionary<string,object>>(Read(configSource));
    var paths=PathsOf(doc);
    string current=Value(paths,"bindings");
    if(!File.Exists(keyFile)){
        var from=new[]{current,From(source,"bindings.ini"),From(root,"bindings.ini"),From(stage,"profile.ini")}
            .First(f=>!String.IsNullOrWhiteSpace(f)&&Path.IsPathRooted(f)&&Path.GetExtension(f).Equals(".ini",StringComparison.OrdinalIgnoreCase)&&File.Exists(f));
        Seed(from,keyFile,tx);
    }
    var dir=Value(paths,"dataDir");
    if(!String.IsNullOrWhiteSpace(dir)&&Path.IsPathRooted(dir)){
       string title=From(dir,"7952987A");
       Seed(From(title,"settings.ini"),From(title,"settings-continued.ini"),tx);
    }
    if(fresh){
       foreach(var name in new[]{"ui.ini","ui.ini.position","experiments.ini","menu-key.txt","prompts-1.3.flag"})
          Seed(From(source,name),From(data,name),tx);
       string profiles=From(source,"presets");
       if(Directory.Exists(profiles)){
          object saved;
          var known=new HashSet<string>(StringComparer.OrdinalIgnoreCase){Value(doc,"activeProfile")};
          if(doc.TryGetValue("profiles",out saved)&&saved is Dictionary<string,object>)
              known.UnionWith(((Dictionary<string,object>)saved).Keys);
          string request=From(source,"sync-request.txt"),ack=From(source,"sync-ack.txt");
          if(File.Exists(request)&&(!File.Exists(ack)||Read(request)!=Read(ack)))
             throw new IOException("Сначала заверши синхронизацию профилей в старой VODKA.");
          foreach(string p in Directory.GetFiles(profiles,"p-*.vpc")){
             Plain(p);
             string first=File.ReadLines(p).FirstOrDefault();
             if(first!=null&&first.StartsWith("VPC1 ",StringComparison.Ordinal)&&known.Contains(first.Substring(5)))
                Seed(p,From(data,"presets/"+Path.GetFileName(p)),tx);
          }
       }
       var active=Value(doc,"activeProfile");
       var selected=From(stage,"selected.txt");
       Write(selected,active=="Default"?"":active);
       Seed(selected,From(data,"presets/selected.txt"),tx);
       var flag=From(stage,"enable");Write(flag,"");
       tx.Add(marker,flag,"-");
    }
    if(!File.Exists(dst)||current!=keyFile||Value(paths,"larpExe")!=From(root,cn[1])){
       paths["larpExe"]=From(root,cn[1]);paths["bindings"]=keyFile;
       string edited=From(stage,"config.json");
       Write(edited,json.Serialize(doc));
       if(Hash(configSource)!=original)throw new IOException("Настройки изменились. Повтори установку.");
       tx.Add(dst,edited,configSource==dst?original:"-");
    }
 }
 internal static string CModel(string root){
    var card=Model.Detect();
    var sibling=Path.Combine(Path.GetDirectoryName(root)??root,"Vodka");
    return Model.Import(root,AppDomain.CurrentDomain.BaseDirectory,CData,card,sibling);
 }
 static string InstallC(string root,string lmb){
    var job=Path.Combine(Path.GetTempPath(),"vp-c-"+Guid.NewGuid().ToString("N"));
    Directory.CreateDirectory(job);
    try{
       var tx=new Transaction();
       StageC(root,tx,job,Profile,StandardConfig,CData,CConfig);
       if(lmb!=null)StageLmb(lmb,tx,job,Profile,StandardConfig);
       CClosed(root);
       if(lmb!=null)LmbClosed(lmb);
       return (tx.Commit()?"Установлено. ":"Уже установлено. ")+(lmb==null?"Vodka Continued. ":"Vodka Continued и LMB. ")+CModel(root);
    }finally{
       if(Path.GetDirectoryName(job)==Path.GetTempPath().TrimEnd('\\')&&(File.GetAttributes(job)&FileAttributes.ReparsePoint)==0)
         try{Directory.Delete(job,true);}catch(IOException){}catch(UnauthorizedAccessException){}
    }
 }
}
