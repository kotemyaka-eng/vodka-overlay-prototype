using System;
using System.Web.Script.Serialization;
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
    internal static readonly string Local=Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
    internal static readonly string Profile=Path.Combine(Local,"VodkaPC");
    static readonly UTF8Encoding utf8=new UTF8Encoding(false);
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
    static string Read(string path){return File.ReadAllText(path,utf8).Replace("\r\n","\n");}
    static void ReplaceFile(string src,string dest,string prior,string expected){
        string tmp=dest+".pc-"+Guid.NewGuid().ToString("N");
        try{
            Copy(src,tmp);
            Plain(dest);
            if(Hash(tmp)!=expected||Hash(dest)!=prior)
                throw new IOException("Во время подготовки файл изменился. Повтори установку.");
            if(prior=="-")File.Move(tmp,dest);else File.Replace(tmp,dest,null);
        }finally{if(File.Exists(tmp))File.Delete(tmp);}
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
            throw new IOException("Сначала укажи папку игры в Vodka Continued и закрой лаунчер.");
        return (Dictionary<string,object>)value;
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
                    ReplaceFile(e.Source,e.FileName,e.Old,e.New);done.Push(e);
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
    internal static string Install(string continued,string lmb) {
        if(continued!=null)return InstallC(continued,lmb);
        if(lmb!=null)return LmbOnly(lmb,Profile,StandardConfig,Path.GetTempPath());
        throw new IOException("Выбери папку установки.");
    }
}
