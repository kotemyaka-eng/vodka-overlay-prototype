using System;
using System.IO;
using System.Collections.Generic;
using System.Diagnostics;
using System.Text;
using System.Text.RegularExpressions;

// A scan is a one-use list of identified legacy files. No wildcards are deleted.
internal sealed class ShaderScan {
    readonly DirectoryInfo root;
    struct Entry {
        public string Folder,Name;
        public long Length,Stamp;
    }
    readonly List<Entry> legacy=new List<Entry>();
    internal long Bytes,Shaders,Pipelines,Other;
    internal int Errors;
    internal int Count {get{return legacy.Count;}}
    static readonly Regex shard=new Regex(@"\A[0-9a-f]{2}\z");
    static readonly Regex hash=new Regex(@"\A[0-9a-f]{62}\z");
    static bool Plain(FileSystemInfo f){return (f.Attributes&FileAttributes.ReparsePoint)==0;}
    internal static string Location(){
        string custom=Environment.GetEnvironmentVariable("LARP_CACHE_DIR");
        if(!String.IsNullOrWhiteSpace(custom))return Path.GetFullPath(custom);
        var dir=new DirectoryInfo(AppDomain.CurrentDomain.BaseDirectory);
        string local=Path.Combine(dir.FullName,"cache");
        bool source=false;
        for(var d=dir;d!=null;d=d.Parent)
            if(File.Exists(Path.Combine(d.FullName,"Cargo.toml"))||Directory.Exists(Path.Combine(d.FullName,".git")))source=true;
        if(!source&&Directory.Exists(local))return local;
        return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"larp","cache");
    }
    ShaderScan(string path){root=new DirectoryInfo(path);}
    bool SafeRoot(){
        for(var d=new DirectoryInfo(root.FullName);d!=null;d=d.Parent)
            if(!d.Exists||!Plain(d))return false;
        return true;
    }
    static bool Old(FileInfo f,byte[] buf){
        using(var input=new FileStream(f.FullName,FileMode.Open,FileAccess.Read,FileShare.Read,4096)){
            if(input.Read(buf,0,16)!=16)return false;
            string id=Encoding.ASCII.GetString(buf,0,4);
            return (id=="VSH1"||id=="VSH2")&&Encoding.ASCII.GetString(buf,12,4)=="DXBC";
        }
    }
    long Visit(DirectoryInfo dir,bool shaders,byte[] buf,int depth){
        long size=0;
        if(!dir.Exists||!Plain(dir)||depth>6)return 0;
        try{
            foreach(var sub in dir.EnumerateDirectories())
                size+=Visit(sub,shaders,buf,depth+1);
            bool check=shaders&&depth==1&&shard.IsMatch(dir.Name);
            foreach(var f in dir.EnumerateFiles()){
                try{
                    if(!Plain(f))continue;
                    size+=f.Length;
                    if(!check||!hash.IsMatch(f.Name)||!Old(f,buf))continue;
                    legacy.Add(new Entry{Folder=dir.Name,Name=f.Name,Length=f.Length,Stamp=f.LastWriteTimeUtc.Ticks});
                    Bytes+=f.Length;
                }catch(IOException){Errors++;}catch(UnauthorizedAccessException){Errors++;}
            }
        }catch(IOException){Errors++;}catch(UnauthorizedAccessException){Errors++;}
        return size;
    }
    internal static ShaderScan Inspect(string path){
        var s=new ShaderScan(path);
        if(!s.SafeRoot())throw new IOException("Cache root unavailable");
        var buf=new byte[16];
        foreach(var key in new[]{"shaders","pipelines","images","dstorage"}){
            long bytes=s.Visit(new DirectoryInfo(Path.Combine(s.root.FullName,key)),key=="shaders",buf,0);
            if(key=="shaders")s.Shaders=bytes;
            else if(key=="pipelines")s.Pipelines=bytes;
            else s.Other+=bytes;
        }
        return s;
    }
    internal static bool RunnerOpen(){
        foreach(string name in new[]{"vodka-continued","vodka","larp","larp-znver5"}){
            var procs=Process.GetProcessesByName(name);
            foreach(var p in procs)p.Dispose();
            if(procs.Length!=0)return true;
        }
        return false;
    }
    internal long RemoveApproved(Func<bool> running){
        long removed=0;
        byte[] buf=new byte[16];
        string current=null;
        if(!SafeRoot()||running())return 0;
        var shaders=new DirectoryInfo(Path.Combine(root.FullName,"shaders"));
        int i=0;
        foreach(var item in legacy){
            if(item.Folder!=current||i++%128==0){
                if(running()||!SafeRoot())break;
                current=item.Folder;
            }
            try{
                var dir=new DirectoryInfo(Path.Combine(shaders.FullName,item.Folder));
                shaders.Refresh();
                if(!shaders.Exists||!Plain(shaders)||!dir.Exists||!Plain(dir))continue;
                var f=new FileInfo(Path.Combine(dir.FullName,item.Name));
                if(!f.Exists||!Plain(f)||f.Length!=item.Length||f.LastWriteTimeUtc.Ticks!=item.Stamp||!Old(f,buf))continue;
                f.Delete();removed+=item.Length;
            }catch(IOException){Errors++;}catch(UnauthorizedAccessException){Errors++;}
        }
        return removed;
    }
}
