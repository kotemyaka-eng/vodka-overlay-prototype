using System;
using System.IO;
using System.Linq;
using System.Text;
using System.Diagnostics;
using System.Collections.Generic;
using System.Web.Script.Serialization;

internal sealed partial class Patch {
    const string OfficialHash="286FD48DE30C2EE1638CFD88CF37002E3E44A0B69317090CFB2F46845283426D";
    const string LauncherHash="8494B6703596CBD0FC3E9E8FF5F7E90700C17421B4F497BA488239847042328A";
    internal static bool MatchesRelease(string root,bool official){
        if(!Found(root,official))return false;
        try{
            if(official)return KnownLauncher(Hash(Path.Combine(root,"vodka-launcher.exe")));
            var meta=File.ReadAllLines(Path.Combine(root,".launcher-source"));
            return new[]{Revision,WindowsRevision}.Any(rev=>meta.Contains("head="+rev)&&meta.Contains("built="+rev));
        }catch(IOException){return false;}catch(UnauthorizedAccessException){return false;}
    }
    internal static readonly string StandardConfig=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData),"app.skuza.vodka","launcher-config.json");
    static readonly JavaScriptSerializer json=new JavaScriptSerializer();
    static string Value(Dictionary<string,object> d,string key){
        object value;
        return d.TryGetValue(key,out value)?value as string??"":"";
    }
    static Dictionary<string,object> PathsOf(Dictionary<string,object> d){
        object value;
        if(!d.TryGetValue("paths",out value)||!(value is Dictionary<string,object>))
            throw new IOException("Сначала укажи папку игры в VODKA и закрой лаунчер.");
        return (Dictionary<string,object>)value;
    }
    internal static string ConfigAt(string dir){
        string local=Path.Combine(dir,"launcher-config.json");
        if(File.Exists(local)||File.Exists(Path.Combine(dir,"vodka-portable.txt")))return local;
        return StandardConfig;
    }
    internal static string FindOfficial(){
        foreach(string dir in new[]{AppDomain.CurrentDomain.BaseDirectory,Path.Combine(Local,"Programs","VODKA"),Path.Combine(Local,"VODKA")}){
            string cfg=ConfigAt(dir);
            try{
                if(File.Exists(cfg)){
                    var exe=Value(PathsOf(json.Deserialize<Dictionary<string,object>>(Read(cfg))),"larpExe");
                    if(File.Exists(exe)&&File.Exists(Path.Combine(Path.GetDirectoryName(exe),"vodka-launcher.exe")))return Path.GetDirectoryName(exe);
                }
            }catch(Exception){}
            if(File.Exists(Path.Combine(dir,"vodka-launcher.exe")))return dir;
        }
        return "";
    }
    internal static bool Found(string dir,bool official){
        if(String.IsNullOrWhiteSpace(dir))return false;
        return official?File.Exists(Path.Combine(dir,"vodka-launcher.exe"))&&File.Exists(Path.Combine(dir,"vodka.exe")):
            File.Exists(Path.Combine(dir,".launcher-source"))&&File.Exists(Path.Combine(dir,"target","release","vodka.exe"));
    }
    static void CheckClosed(Patch official,Patch americas){
        (official??americas).CheckGame();
        foreach(string name in new[]{"VodkaMenu","vodka-launcher","AmericasLauncher","Americas Launcher"}){
            if(name=="vodka-launcher"&&official==null||name.StartsWith("Americas")&&americas==null)continue;
            foreach(var p in Process.GetProcessesByName(name))using(p){
                if(!p.HasExited)throw new IOException("Закрой "+name+" и повтори установку.");
            }
        }
    }
    static void Plain(string file){
        if(File.Exists(file)&&(File.GetAttributes(file)&FileAttributes.ReparsePoint)!=0)
            throw new IOException("Файл является ссылкой: "+file);
        for(var d=new DirectoryInfo(Path.GetDirectoryName(file));d!=null;d=d.Parent)
            if(d.Exists&&(d.Attributes&FileAttributes.ReparsePoint)!=0)throw new IOException("Папка является ссылкой: "+d.Name);
    }
    sealed class Edit {
        internal string FileName,Source,Old,New;
        internal byte[] Original;
        internal void Restore(){
            if(Old=="-"){File.Delete(FileName);return;}
            string temp=FileName+".pc-"+Guid.NewGuid().ToString("N");
            try{
                using(var output=new FileStream(temp,FileMode.CreateNew,FileAccess.Write,FileShare.None))
                    output.Write(Original,0,Original.Length);
                if(Hash(temp)!=Old||Hash(FileName)!=New)throw new IOException("Файл изменился во время отката.");
                File.Replace(temp,FileName,null);
            }finally{if(File.Exists(temp))File.Delete(temp);}
        }
    }
    sealed class Transaction {
        readonly List<Edit> edits=new List<Edit>();
        internal void Add(string dest,string from,string expected=null){
            Plain(dest);
            if(edits.Any(e=>String.Equals(e.FileName,dest,StringComparison.OrdinalIgnoreCase)))throw new IOException("Две установки указывают на один файл.");
            string prior=Hash(dest);
            if(expected!=null&&expected!=prior)throw new IOException("Файл изменился во время подготовки: "+dest);
            var edit=new Edit{FileName=dest,Source=from,Old=prior,New=Hash(from)};
            if(dest==from&&edit.New!=prior)throw new IOException("Файл изменился во время проверки: "+dest);
            edits.Add(edit);
        }
        internal bool Commit(){
            if(!edits.Any(e=>e.Old!=e.New))return false;
            var done=new Stack<Edit>();
            try{
                // Keep only changed originals in RAM, until commit or rollback finishes.
                foreach(var e in edits){
                    if(e.New=="-"||Hash(e.FileName)!=e.Old)throw new IOException("Проверка не пройдена: "+e.FileName);
                    if(e.New==e.Old||e.Old=="-")continue;
                    e.Original=File.ReadAllBytes(e.FileName);
                    using(var sha=System.Security.Cryptography.SHA256.Create()){
                        if(BitConverter.ToString(sha.ComputeHash(e.Original)).Replace("-","")!=e.Old)
                            throw new IOException("Файл изменился во время проверки: "+e.FileName);
                    }
                }
                foreach(var e in edits){
                    if(e.Old==e.New)continue;
                    if(Hash(e.FileName)!=e.Old)throw new IOException("Файл изменился во время установки: "+e.FileName);
                    ReplaceFile(e.Source,e.FileName);done.Push(e);
                    if(Hash(e.FileName)!=e.New)throw new IOException("Ошибка записи: "+e.FileName);
                }
                return true;
            }catch(Exception failure){
                var conflicts=new List<string>();
                while(done.Count!=0){
                    var e=done.Pop();
                    try{
                        if(Hash(e.FileName)!=e.New){conflicts.Add(e.FileName);continue;}
                        e.Restore();
                        if(Hash(e.FileName)!=e.Old)conflicts.Add(e.FileName);
                    }catch(Exception){conflicts.Add(e.FileName);}
                }
                if(conflicts.Count>0)throw new IOException("Откат неполный. Проверь файлы: "+String.Join(", ",conflicts),failure);
                throw;
            }finally{
                foreach(var e in edits)if(e.Original!=null){
                    Array.Clear(e.Original,0,e.Original.Length);
                    e.Original=null;
                }
            }
        }
    }
    internal static string ApplyAll(Patch official,Patch americas,string config,string lmb=null){
        if(lmb!=null&&official==null&&americas==null)return LmbOnly(lmb,Profile,StandardConfig,Profile);
        if(official==null&&americas==null)throw new IOException("Выбери папку установки.");
        if(official!=null&&!MatchesRelease(official.Root,true))official=null;
        if(americas!=null&&!MatchesRelease(americas.Root,false))americas=null;
        if(official==null&&americas==null)throw new IOException("Сначала обнови VODKA до "+PatchVersion.Number+". Старые версии пропущены.");
        var main=official??americas;
        string data=main.Data;
        CheckClosed(official,americas);
        Directory.CreateDirectory(data);
        var selected=new[]{official,americas}.Where(p=>p!=null).ToArray();
        foreach(var p in selected){
            if(!Found(p.Root,p==official))throw new IOException("Не найдена установка: "+p.Root);
            foreach(string name in files)Plain(Path.Combine(p.Release,name));
        }
        string job=Path.Combine(data,"build-"+Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(job);
        try{
            main.log("Проверяю файлы и версию VODKA…");
            Unpack(job);
            string exe=Path.Combine(job,"vodka.exe"),menu=Path.Combine(job,"VodkaMenu.exe");
            string shared=Path.Combine(data,"bindings.ini");
            var tx=new Transaction();
            string editedConfig=null;
            string keys=null;
            string sharedHash=Hash(shared);
            string revision=null;
            string configHash=null;
            if(official!=null){
                string dest=official.Release;
                var hash=Hash(Path.Combine(dest,"vodka.exe"));
                string launcher=Path.Combine(dest,"vodka-launcher.exe");
                string launcherHash=Hash(launcher);
                if(!KnownLauncher(launcherHash)||(hash!=OfficialHash&&hash!=Hash(exe)))
                    throw new IOException("Нужна оригинальная VODKA "+PatchVersion.Number+" для Windows. Другая сборка не изменена.");
                tx.Add(launcher,Path.Combine(job,CustomLauncher),launcherHash);
                if(String.IsNullOrEmpty(config)||!File.Exists(config))throw new IOException("Сначала открой VODKA, укажи игру и закрой лаунчер.");
                Plain(config);
                configHash=Hash(config);
                var settings=json.Deserialize<Dictionary<string,object>>(Read(config));
                var paths=PathsOf(settings);
                string target=Value(paths,"larpExe");
                if(!String.IsNullOrWhiteSpace(target)&&!String.Equals(Path.GetFullPath(target),Path.Combine(dest,"vodka.exe"),StringComparison.OrdinalIgnoreCase))
                    throw new IOException("Выбранная папка не совпадает с путём ядра в настройках VODKA.");
                string configured=Value(paths,"bindings");
                string fallback=Path.Combine(dest,"bindings.ini");
                if(!String.IsNullOrWhiteSpace(configured)&&File.Exists(configured)){
                    if(!Path.IsPathRooted(configured)||!String.Equals(Path.GetExtension(configured),".ini",StringComparison.OrdinalIgnoreCase))
                        throw new IOException("Проверь путь к bindings.ini в VODKA.");
                    Plain(configured);
                    keys=configured;
                }else if(File.Exists(fallback))keys=fallback;
                else{
                    string game=Value(paths,"gameDir");
                    if(!String.IsNullOrEmpty(game)&&File.Exists(Path.Combine(game,"bindings.ini")))keys=Path.Combine(game,"bindings.ini");
                }
                bool migrated=MigrateProfiles(data,job,configHash,settings,paths,tx,sharedHash,ref keys,main.log);
                if(migrated||!String.Equals(configured,shared,StringComparison.OrdinalIgnoreCase)){
                    paths["bindings"]=shared;
                    editedConfig=Path.Combine(job,"launcher-config.json");
                    Write(editedConfig,json.Serialize(settings));
                    if(Value(PathsOf(json.Deserialize<Dictionary<string,object>>(Read(editedConfig))),"bindings")!=shared)
                        throw new IOException("Не удалось проверить настройки VODKA.");
                }
            }
            if(americas!=null){
                revision=americas.Version();
                if(String.IsNullOrEmpty(revision))throw new IOException("Сначала выполни сборку Vodka в Americas Launcher.");
                if(!americas.Compatible(job,revision)){
                    throw new IOException("Проверь сборку Vodka "+PatchVersion.Number+" в Americas Launcher. Файлы отличаются.");
                }
            }
            if(!Run(exe,"--version",Path.GetDirectoryName(exe)).Contains("vodka"))throw new IOException("Проверка ядра не пройдена.");
            string active=americas==null?null:Path.Combine(americas.Release,"bindings.ini");
            if(keys==null&&File.Exists(shared))keys=shared;
            if(keys==null&&File.Exists(active))keys=active;
            if(keys==null)keys=Path.Combine(job,"profile.ini");
            Plain(keys);
            if(!File.ReadLines(keys).Any(s=>s.Contains("=")))throw new IOException("Пустой файл управления. Проверь bindings.ini.");
            tx.Add(shared,keys,sharedHash);
            foreach(var p in selected){
                tx.Add(Path.Combine(p.Release,"VodkaMenu.exe"),menu);
                tx.Add(Path.Combine(p.Release,"vodka.exe"),exe);
            }
            if(official!=null){
                if(Hash(config)!=configHash)throw new IOException("Настройки VODKA изменились. Повтори установку.");
                tx.Add(config,editedConfig??config,configHash);
            }
            if(americas!=null&&revision!=americas.Version())throw new IOException("Americas Launcher обновил сборку. Повтори установку.");
            CheckClosed(official,americas);
            main.log("Устанавливаю F9 и F10. До завершения возможен откат при ошибке.");
            if(lmb!=null)StageLmb(lmb,tx,job,Profile,StandardConfig);
            CheckClosed(official,americas);
            bool changed=tx.Commit();
            var card=Model.Detect();
            var status=selected.Select(p=>Model.Import(p.Release,AppDomain.CurrentDomain.BaseDirectory,data,card)).Distinct().ToArray();
            return (changed?"Патч установлен.":"Патч уже установлен.")+" Открой игру через выбранный лаунчер.\r\n"+String.Join("\r\n",status);
        }finally{
            if(Path.GetDirectoryName(Path.GetFullPath(job))==data&&(File.GetAttributes(job)&FileAttributes.ReparsePoint)==0){
                try{Directory.Delete(job,true);}catch(IOException){}catch(UnauthorizedAccessException){}
            }
        }
    }
}
