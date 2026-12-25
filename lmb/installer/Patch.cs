using System;
using System.IO;
using System.IO.Compression;
using System.Reflection;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;
using System.Collections.Generic;
using System.Linq;
using System.Diagnostics;
using System.Threading;
using System.Threading.Tasks;
using System.Drawing;
using System.Windows.Forms;

[assembly:AssemblyTitle("Vodka Patch · F9 + F10 RU / EN")]
[assembly:AssemblyVersion(PatchVersion.File)]
[assembly:AssemblyFileVersion(PatchVersion.File)]
[assembly:AssemblyDescription("Счётчик F9, эксклюзивный режим и меню F10 на русском и английском, подсказки кнопок и профиль клавиатуры Vodka")]

internal sealed partial class Patch {
    // The Windows build and the tagged launcher revision share all runner inputs.
    internal const string WindowsRevision="91e3fde53d937761497c1f7ceec9d54c5f6acbbf";
    internal const string Revision="330ec3044bb28214297d22537148ecd81efd78fd";
    internal static readonly string Local=Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
    internal static readonly string Profile=Path.Combine(Local,"VodkaPC");
    internal static readonly string DefaultRoot=Path.Combine(Local,"AmericasLauncher","sources","vodka");
    internal readonly string Root,Data,Release;
    readonly Action<string> log;
    readonly StringComparer ci=StringComparer.OrdinalIgnoreCase;
    static readonly UTF8Encoding utf8=new UTF8Encoding(false);
    static readonly string[] files={"vodka.exe","VodkaMenu.exe","bindings.ini"};
    internal Patch(string root,string profile,Action<string> progress,bool official=false){
        Root=Path.GetFullPath(root);Data=Path.GetFullPath(profile);
        Release=official?Root:Path.Combine(Root,"target","release");log=progress;
    }
    internal static string Hash(string path) {
        if(!File.Exists(path))return "-";
        using(var input=File.OpenRead(path))using(var sha=SHA256.Create())
            return BitConverter.ToString(sha.ComputeHash(input)).Replace("-","");
    }
    internal static string From(string path,string rel){
        string normalized=Path.GetFullPath(Path.Combine(path,rel));
        if(!normalized.StartsWith(Path.GetFullPath(path).TrimEnd('\\')+"\\",StringComparison.OrdinalIgnoreCase))
            throw new IOException("Недопустимый путь в пакете.");
        return normalized;
    }
    internal static void Copy(string from,string dest){
        Directory.CreateDirectory(Path.GetDirectoryName(dest));
        File.Copy(from,dest,true);
        if(Hash(from)!=Hash(dest))throw new IOException("Ошибка копирования "+Path.GetFileName(dest));
    }
    static void Write(string file,string content){
        Directory.CreateDirectory(Path.GetDirectoryName(file));
        var tmp=file+"."+Guid.NewGuid().ToString("N")+".part";
        File.WriteAllText(tmp,content,utf8);
        if(File.Exists(file)) File.Replace(tmp,file,null);
        else File.Move(tmp,file);
    }
    internal static void Unpack(string dir){
        using(var stream=Assembly.GetExecutingAssembly().GetManifestResourceStream("Payload"))
        using(var zip=new ZipArchive(stream,ZipArchiveMode.Read)){
            foreach(var entry in zip.Entries){
                if(entry.Name.Length==0)continue;
                string dest=From(dir,entry.FullName);
                Directory.CreateDirectory(Path.GetDirectoryName(dest));
                entry.ExtractToFile(dest);
            }
        }
        foreach(var line in File.ReadAllLines(Path.Combine(dir,"manifest.sha256"))){
            if(Hash(From(dir,line.Substring(65)))!=line.Substring(0,64))
                throw new IOException("Ошибка проверки целостности патча.");
        }
    }
    static string Tool(string command,string standard){
        if(File.Exists(standard))return standard;
        foreach(string part in (Environment.GetEnvironmentVariable("PATH")??"").Split(';')){
            if(!Path.IsPathRooted(part))continue;
            string path=Path.Combine(part,command);
            if(File.Exists(path))return path;
        }
        throw new IOException("Не найден "+command+". Установи инструменты сборки через Americas Launcher.");
    }
    internal static string Git(){return Tool("git.exe",Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles),"Git","cmd","git.exe"));}
    static string Quote(string s){return "\""+s+"\"";}
    static string Run(string exe,string args,string cwd,bool cargo=false){
        var info=new ProcessStartInfo(exe,args){
            WorkingDirectory=cwd,UseShellExecute=false,CreateNoWindow=true,RedirectStandardError=true,
            RedirectStandardOutput=true,StandardOutputEncoding=utf8,StandardErrorEncoding=utf8
        };
        if(cargo){
            info.EnvironmentVariables["RUSTFLAGS"]="-C target-cpu=x86-64-v3";
            info.EnvironmentVariables["CARGO_TARGET_DIR"]=Path.Combine(cwd,"target");
            info.EnvironmentVariables["PATH"]=Path.GetDirectoryName(exe)+";"+info.EnvironmentVariables["PATH"];
        }
        using(var p=Process.Start(info)){
            var err=p.StandardError.ReadToEndAsync();
            string output=p.StandardOutput.ReadToEnd();p.WaitForExit();
            var error=err.GetAwaiter().GetResult();
            if(p.ExitCode!=0){
                if(error.Length>1500)error=error.Substring(error.Length-1500);
                throw new IOException(Path.GetFileName(exe)+" ("+p.ExitCode+"). "+error);
            }
            return output;
        }
    }
    static string Read(string path){return File.ReadAllText(path,utf8).Replace("\r\n","\n");}
    internal static void Merge(string bundle,string tree,string rel){
        var target=From(tree,rel);
        var original=From(Path.Combine(bundle,"base"),rel);
        var modified=From(Path.Combine(bundle,"modern"),rel);
        var previous=From(Path.Combine(bundle,"prior"),rel);
        if(!File.Exists(previous))previous=original;
        if(!File.Exists(original)){
            if(File.Exists(target)&&Read(target)!=Read(modified))throw new IOException("В новой версии уже есть свой файл "+rel);
            if(!File.Exists(target))Copy(modified,target);
            return;
        }
        if(!File.Exists(target))throw new IOException("В новой версии отсутствует "+rel);
        string current=Read(target),vanilla=Read(original);
        if(current==Read(modified))return;
        if(current==vanilla || current==Read(previous)){Copy(modified,target);return;}
        var diff=Path.Combine(bundle,"merge");
        Directory.CreateDirectory(diff);
        File.WriteAllText(Path.Combine(diff,"current"),current,utf8);
        File.WriteAllText(Path.Combine(diff,"new"),Read(modified),utf8);
        // An identical base and patch would accept any replacement as a successful merge.
        foreach(var baseline in new[]{vanilla,Read(previous)}.Distinct().Where(b=>b!=Read(modified))){
            File.WriteAllText(Path.Combine(diff,"baseline"),baseline,utf8);
            try{
                string merged=Run(Git(),"merge-file -p current baseline new",diff);
                if(merged.Length>0&&!merged.Contains("<<<<<<< ")){File.WriteAllText(target,merged,utf8);return;}
            }catch(IOException){ }
        }
        throw new IOException("Конфликт с обновлением в "+rel+". Нужна адаптация патча к этой версии.");
    }
    internal static string[] Paths(string dir){
        var root=Path.Combine(dir,"modern");
        return Directory.GetFiles(root,"*",SearchOption.AllDirectories).Select(f=>f.Substring(root.Length+1)).ToArray();
    }
    static void CloneFolder(string source,string destination){
        Directory.CreateDirectory(destination);
        foreach(var item in Directory.EnumerateFileSystemEntries(source)){
            if((File.GetAttributes(item)&FileAttributes.ReparsePoint)!=0)throw new IOException("Обнаружена ссылка внутри исходников: "+item);
            string dst=Path.Combine(destination,Path.GetFileName(item));
            if(Directory.Exists(item))CloneFolder(item,dst);
            else File.Copy(item,dst);
        }
    }
    internal void Prepare(string bundle,string tree){
        Directory.CreateDirectory(tree);
        foreach(string name in new[]{"crates","apps","shaders","third-party","scripts",".cargo"}){
            string src=Path.Combine(Root,name);
            if(Directory.Exists(src))CloneFolder(src,Path.Combine(tree,name));
        }
        foreach(string name in new[]{"Cargo.toml","Cargo.lock","rust-toolchain.toml",".larp-root","LICENSE","README.md"}){
            string src=Path.Combine(Root,name);
            if(File.Exists(src))Copy(src,Path.Combine(tree,name));
        }
        foreach(string rel in Paths(bundle))Merge(bundle,tree,rel);
    }
    static string Build(string tree){
        string cargo=Tool("cargo.exe",Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile),".cargo","bin","cargo.exe"));
        Run(cargo,"build --release --locked --offline -p larp",tree,true);
        string result=Path.Combine(tree,"target","release","vodka.exe");
        if(!File.Exists(result))throw new IOException("Сборка не создала vodka.exe.");
        return result;
    }
    // Git archive and checkout can use different line endings on Windows.
    static string SourceDigest(string path){
        if(!File.Exists(path))return "-";
        byte[] bytes=File.ReadAllBytes(path);
        int length=bytes.Length;
        if(Array.IndexOf(bytes,(byte)0)<0 && Array.IndexOf(bytes,(byte)13)>=0){
            int write=0;
            for(int i=0;i<length;i++){
                if(bytes[i]==13 && i+1<length && bytes[i+1]==10)continue;
                bytes[write++]=bytes[i];
            }
            length=write;
        }
        using(var sha=SHA256.Create())
            return BitConverter.ToString(sha.ComputeHash(bytes,0,length)).Replace("-","");
    }
    internal bool Compatible(string bundle,string revision){
        if(revision!=Revision&&revision!=WindowsRevision)return false;
        foreach(var line in File.ReadAllLines(Path.Combine(bundle,"sources.sha256"))){
            string rel=line.Substring(65),path=From(Root,rel);
            if(SourceDigest(path)!=line.Substring(0,64))return false;
        }
        return true;
    }
    void CheckGame(){
        foreach(var p in Process.GetProcessesByName("vodka"))using(p){
            if(!p.HasExited)throw new IOException("Сохрани игру и закрой Vodka перед применением патча.");
        }
    }
    internal static void ReplaceFile(string src,string dest){
        string tmp=dest+".pc-"+Guid.NewGuid().ToString("N");
        try{
            Copy(src,tmp);
            if(File.Exists(dest))File.Replace(tmp,dest,null);else File.Move(tmp,dest);
        }finally{if(File.Exists(tmp))File.Delete(tmp);}
    }
    string Version(){
        var tag=Path.Combine(Root,".launcher-source");
        if(!File.Exists(tag))return "";
        var head=File.ReadLines(tag).FirstOrDefault(s=>s.StartsWith("head="));
        var built=File.ReadLines(tag).FirstOrDefault(s=>s.StartsWith("built="));
        if(head!=null && (built==null||head.Substring(5)!=built.Substring(6)))
            throw new IOException("Сначала собери обновлённую Vodka в Americas Launcher.");
        return head==null?"":head.Substring(5);
    }
    internal string Apply(){return ApplyAll(null,this,null);}
}
