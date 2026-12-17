using System;
using System.Collections.Generic;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Reflection;
using System.Security.Cryptography;
using System.Text;
using System.Text.RegularExpressions;

internal sealed partial class Patch {
    const string CustomLauncher="VodkaLauncher.exe";
    static readonly Lazy<string> customLauncherHash=new Lazy<string>(delegate {
        using(var input=Assembly.GetExecutingAssembly().GetManifestResourceStream("Payload"))
        using(var archive=new ZipArchive(input,ZipArchiveMode.Read))
        using(var reader=new StreamReader(archive.GetEntry("manifest.sha256").Open(),utf8)){
            string line;
            while((line=reader.ReadLine())!=null)
                if(line.Length==65+CustomLauncher.Length && line.Substring(64)==" "+CustomLauncher)return line.Substring(0,64);
            throw new InvalidDataException("В пакете не найден лаунчер VODKA.");
        }
    });
    // Also permit the exact previously released 2.5 pair for this upstream tag.
    const string PreviousLauncher="14ADA933265730963F2FD7D22A0D42EC81853D4644FDDDDF22F62CAC141EC9DB";
    const string PreviousRunner="C32F32AE00EDEED07486EA253E9A477F889D093BD7CCE5FF0E9DDC108EE61251";
    static bool KnownLauncher(string hash){return hash==LauncherHash||hash==PreviousLauncher||hash==customLauncherHash.Value;}


    sealed class ImportProfile {
        internal readonly Dictionary<string,string> Values=new Dictionary<string,string>();
        internal string Name,Hash,Bindings,Experiments;
    }

    static ImportProfile LoadProfile(string file,Dictionary<string,string[]> allowed,Transaction tx){
        Plain(file);
        if(new FileInfo(file).Length>262144)throw new IOException("Слишком большой пресет: "+Path.GetFileName(file));
        string hash=Hash(file);
        string text=Read(file);
        int part=text.IndexOf("\n[bindings]\n",StringComparison.Ordinal);
        if(!text.StartsWith("VPC1 ",StringComparison.Ordinal)||part<0)return null;
        string[] lines=text.Substring(0,part).Split('\n');
        string name=lines[0].Substring(5);
        if(lines.Length<2||!lines[1].StartsWith("menu_key=",StringComparison.Ordinal)
            ||String.IsNullOrWhiteSpace(name)||name.Length>40||name.Trim()!=name||name.Any(Char.IsControl)
            ||!String.Equals(Path.GetFileName(file),"p-"+name+".vpc",StringComparison.OrdinalIgnoreCase))return null;
        var item=new ImportProfile{Name=name,Hash=hash,Bindings=text.Substring(part+"\n[bindings]\n".Length)};
        var experiments=new StringBuilder();
        foreach(string line in lines.Skip(2)){
            int eq=line.IndexOf('=');
            if(eq<1)continue;
            string key=line.Substring(0,eq),value=line.Substring(eq+1).Trim();
            if(key.StartsWith("LARP_",StringComparison.Ordinal)||key.StartsWith("VODKA_",StringComparison.Ordinal)){
                experiments.Append(line).Append('\n');
                continue;
            }
            string[] choices;
            if(allowed.TryGetValue(key,out choices)&&choices.Contains(value))item.Values[key]=value;
        }
        item.Experiments=experiments.ToString();
        tx.Add(file,file,hash);
        return item;
    }

    static Dictionary<string,object> PortableLaunch(Dictionary<string,object> settings){
        object raw;
        var launch=settings.TryGetValue("launch",out raw)?raw as Dictionary<string,object>:null;
        var portable=launch==null?new Dictionary<string,object>():new Dictionary<string,object>(launch);
        foreach(var key in new[]{"mfgUnlocker","ultimateEdition","viceCityPack","gameLanguage","disableNativeMods",
                                  "autoMinimize","gpuCrashDiagnostics"})portable.Remove(key);
        return portable;
    }

    static bool MigrateProfiles(string data,string job,string configHash,Dictionary<string,object> settings,
                                Dictionary<string,object> paths,Transaction tx,string sharedHash,ref string keys,Action<string> log){
        string marker=Path.Combine(data,"sync-v1.enabled");
        Plain(marker);
        if(File.Exists(marker))return false;
        string flag=Path.Combine(job,"enable-sync");
        Write(flag,"");
        tx.Add(marker,flag,"-");
        string folder=Path.Combine(data,"presets");
        string selected=Path.Combine(folder,"selected.txt");
        Plain(selected);
        if(!Directory.Exists(folder))return false;
        var allowed=File.ReadLines(Path.Combine(job,"profile-options.tsv"))
            .Select(line=>line.Split('\t')).ToDictionary(fields=>fields[0],fields=>fields.Skip(1).ToArray());
        var saved=new Dictionary<string,ImportProfile>(StringComparer.OrdinalIgnoreCase);
        foreach(var file in Directory.GetFiles(folder,"p-*.vpc")){
            var profile=LoadProfile(file,allowed,tx);
            if(profile!=null&&!String.Equals(profile.Name,"Default",StringComparison.OrdinalIgnoreCase))
                saved.Add(profile.Name,profile);
        }
        if(saved.Count==0)return false;

        object raw;
        var profiles=settings.TryGetValue("profiles",out raw)?raw as Dictionary<string,object>:new Dictionary<string,object>();
        if(profiles==null)throw new InvalidDataException("Не удалось прочитать профили VODKA.");
        string active=Value(settings,"activeProfile");
        bool changed=false;
        var portable=PortableLaunch(settings);
        var taken=new HashSet<string>(profiles.Keys,StringComparer.OrdinalIgnoreCase);
        taken.Add(active);
        foreach(var item in saved.Values){
            if(!taken.Add(item.Name))continue;
            profiles.Add(item.Name,new Dictionary<string,object>{{"launch",portable},{"settings",item.Values}});
            changed=true;
        }
        if(changed)settings["profiles"]=profiles;
        return changed;
    }
}
