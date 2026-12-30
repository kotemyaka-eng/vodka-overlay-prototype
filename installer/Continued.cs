using System;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Diagnostics;
using System.Reflection;
using System.Collections.Generic;

internal sealed partial class Patch {
 internal const string CVersion="1.1.5";
 static string CData {get{return Path.Combine(Local,"VodkaPC-Continued");}}
 static readonly string CConfig=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData),"app.skuza.vodka.continued","launcher-config.json");
 static readonly string[] cn={"vodka-continued-launcher.exe","vodka-continued.exe","VodkaMenu.exe","native/hustler_game.dll"};
 static readonly string[] origC={"4CAAFDE61C97FAADF60116E9C95028FBBB733EF6E8C43BB59ED3F383DC3495BD","70414A14A0CA3FE88D0A6420F4A66ACBEF43332F0F5714FA4583EB1FF790C9ED","-","A5C9A5D6DA0EADD4B92D70322BEE0D1A4B3FCC80017F3ABB8E4D6309771FEBD2"};
 static readonly string[] nativeFiles={"native/vodka-native.exe","native/hustler.exe","native/shadermaker.exe","native/packtool.exe"};
 static readonly string[] nativeHashes={"1EE8A6D973E85E7824FD0F7C061A4F3F074D5F36252818617B12D376B820EDC4","F3FAB31CF0616E7CF84A2ED1869D359B892C0B4D33CC43182C1E7F8352961836","033E4E343A533362EDAC6E974B395B52C6BEF08E846247C4C8D6135B4CBAB724","4DE1B75010ED0EDAA5D1029A9ADD9EFFE11B9D875357F59D010069CAEAF92599"};
 const string Menu113="5538A9CF92DA46FB22A73180B10B9CCFB4D34894678068F37A3FF50753D6593C";
 const string Menu112="BEE421640FB107E246A238E5F4DE7CC0921F621DFE116C6D474DA322B89CDB5D";
 const string PreviousMenu="08433AF1EC734334F650CF0A0465691AF627455219D4A10EB2A709DF87397EC0";
 const string Menu114="1D8698508EF3602C0E0938A5979DC2B2EE27AFD2BF85BE724CC28725B1ADE205";
 static bool KnownC(int n,string digest){
   return digest==origC[n] || digest==CHashes.Files[n] || (n==2&&(digest==PreviousMenu||digest==Menu112||digest==Menu113||digest==Menu114));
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
       for(int n=0;n<nativeFiles.Length;n++){
          string helper=From(dir,nativeFiles[n]);Plain(helper);
          if(Hash(helper)!=nativeHashes[n])return false;
       }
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
    foreach(var n in cn.Take(3).Concat(nativeFiles))foreach(var p in Process.GetProcessesByName(Path.GetFileNameWithoutExtension(n)))using(p){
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
          Directory.CreateDirectory(Path.GetDirectoryName(f));
          zip.GetEntry(cn[n]).ExtractToFile(f);
          if(Hash(f)!=CHashes.Files[n])throw new IOException("Повреждён пакет Continued.");
          var dest=From(root,cn[n]);var was=Hash(dest);
          if(!KnownC(n,was))throw new IOException("Continued обновилась во время установки.");
          tx.Add(dest,f,was);
       }
       var license=From(stage,"vp-continued-licenses.txt");
       zip.GetEntry("vp-continued-licenses.txt").ExtractToFile(license);
       if(Hash(license)!=CHashes.Files[5])throw new IOException("Повреждены лицензии Continued.");
       tx.Add(From(root,"vp-continued-licenses.txt"),license);
       var keys=From(stage,"profile.ini");
       zip.GetEntry("profile.ini").ExtractToFile(keys);
       if(Hash(keys)!=CHashes.Files[4])throw new IOException("Повреждена раскладка Continued.");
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
       if(!FitsC(root))throw new IOException("Состав Continued изменился. Повтори установку.");
       CClosed(root);
       if(lmb!=null)LmbClosed(lmb);
       return (tx.Commit()?"Установлено. ":"Уже установлено. ")+(lmb==null?"Vodka Continued. ":"Continued и LMB. В LMB запусти Native Setup. ")+CModel(root);
    }finally{
       if(Path.GetDirectoryName(job)==Path.GetTempPath().TrimEnd('\\')&&(File.GetAttributes(job)&FileAttributes.ReparsePoint)==0)
         try{Directory.Delete(job,true);}catch(IOException){}catch(UnauthorizedAccessException){}
    }
 }
}
