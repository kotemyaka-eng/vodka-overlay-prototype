using System;
using System.IO;
using System.Linq;
using System.Management;
using System.Text.RegularExpressions;
using System.Runtime.InteropServices;
using System.Security.Cryptography.X509Certificates;

internal static class Model {
    internal const string Name="nvngx_dlssnr.dll";
    // NVIDIA DLSSNR, x64, 310.9.16.0. Only import the verified build.
    internal const string Digest="2BC19BC09A7B89DD44F73E2AC0108FCC586E2154BDD0830F242F4F040E28789F";
    internal const string CompatDigest="CDFA6C1EC784867182164C7836F324F087B5C9F374D0C9FE46F54999FEABF3ED";
    internal enum Card { Unknown, Ngx, Compat }
    internal static Card Identify(string adapter){
        var m=Regex.Match(adapter??"", @"\bGeForce\s+RTX\s+([2-5])0[1-9]\d(?:Ti|D)?\b", RegexOptions.IgnoreCase|RegexOptions.CultureInvariant);
        return !m.Success?Card.Unknown:m.Groups[1].Value=="5"?Card.Ngx:Card.Compat;
    }
    internal static Card Detect(){
        try{
            using(var query=new ManagementObjectSearcher("SELECT Name FROM Win32_VideoController"))
            using(var result=query.Get()){
                var cards=result.Cast<ManagementObject>().Select(m=>Identify(Convert.ToString(m["Name"]))).ToArray();
                return cards.Contains(Card.Ngx)?Card.Ngx:cards.Contains(Card.Compat)?Card.Compat:Card.Unknown;
            }
        }catch(Exception){return Card.Unknown;}
    }
    [StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)]
    struct FileInfoW {
        public uint Size;
        [MarshalAs(UnmanagedType.LPWStr)] public string Path;
        public IntPtr Handle,Subject;
    }
    [StructLayout(LayoutKind.Sequential)]
    struct Trust {
        public uint Size;
        public IntPtr Policy,Sip;
        public uint UI,Revocation,Choice;
        public IntPtr File;
        public uint Action;
        public IntPtr State,Url;
        public uint Flags,Context;
        public IntPtr Signature;
    }
    [DllImport("wintrust.dll",ExactSpelling=true)]
    static extern int WinVerifyTrust(IntPtr owner,ref Guid action,ref Trust data);
    internal static bool Verified(string path,Card card){
        if(card==Card.Unknown||!File.Exists(path)||(File.GetAttributes(path)&FileAttributes.ReparsePoint)!=0)return false;
        var candidate=new FileInfo(path);
        if(candidate.FullName.StartsWith(@"\\")||candidate.Length>512L*1024*1024)return false;
        for(var d=candidate.Directory;d!=null;d=d.Parent)
            if((d.Attributes&FileAttributes.ReparsePoint)!=0)return false;
        using(var file=new FileStream(path,FileMode.Open,FileAccess.Read,FileShare.Read)){
            string hash;
            using(var sha=System.Security.Cryptography.SHA256.Create())
                hash=BitConverter.ToString(sha.ComputeHash(file)).Replace("-","");
            if(card==Card.Compat)return hash==CompatDigest;
            if(file.Length!=266424944 || hash!=Digest)return false;
            var info=new FileInfoW{Size=(uint)Marshal.SizeOf(typeof(FileInfoW)),Path=path,Handle=file.SafeFileHandle.DangerousGetHandle()};
            var ptr=Marshal.AllocHGlobal((int)info.Size);
            try{
                Marshal.StructureToPtr(info,ptr,false);
                var data=new Trust{Size=(uint)Marshal.SizeOf(typeof(Trust)),UI=2,Choice=1,File=ptr,Flags=0x1000};
                var id=new Guid("00AAC56B-CD44-11d0-8CC2-00C04FC295EE");
                if(WinVerifyTrust(new IntPtr(-1),ref id,ref data)!=0)return false;
                using(var signer=new X509Certificate2(X509Certificate.CreateFromSignedFile(path))){
                    return signer.GetNameInfo(X509NameType.SimpleName,false)=="NVIDIA Corporation";
                }
            }finally{
                Marshal.DestroyStructure(ptr,typeof(FileInfoW));Marshal.FreeHGlobal(ptr);
            }
        }
    }

    // Optional sidecar. A missing model must never stop an ordinary install.
    internal static string Import(string release,string setupDirectory,string profile,Card card,string sibling=null){
        if(card==Card.Unknown)return "DLSS 5 пропущен. Не определена GeForce RTX 20–50.";
        bool legacy=card==Card.Compat;
        string sub=legacy?"dlss-nr-compat":"dlss";
        string label=legacy?"openNR":"NVIDIA NGX";
        string tmp=null;
        try{
            string folder=Path.Combine(release,sub);
            string dest=Path.Combine(folder,Name);
            foreach(var installed in legacy?new[]{dest}:new[]{dest,Path.Combine(release,Name)}){
                if(File.Exists(installed))return Verified(installed,card)?"Модель "+label+" уже установлена.":"Файл "+label+" отличается от проверенного. Оставлен без изменений.";
            }
            var candidates=new[]{Path.Combine(setupDirectory,"Vodka Models",sub,Name),
                Path.Combine(sibling??setupDirectory,sub,Name),
                Path.Combine(setupDirectory,sub,Name),Path.Combine(profile,"models",sub,Name),
                Path.Combine(setupDirectory,"Vodka Models",Name),
                Path.Combine(setupDirectory,Name),Path.Combine(profile,"models",Name),
                Path.Combine(release,"M0ModMenu","neural",Name)};
            string model=candidates.FirstOrDefault(path=>Verified(path,card));
            if(model==null)return "Нет "+label+". Нужен файл Vodka Models\\"+sub+"\\"+Name+" рядом с установщиком.";
            Directory.CreateDirectory(folder);
            if((File.GetAttributes(folder)&FileAttributes.ReparsePoint)!=0)return "DLSS 5 пропущен. Папка dlss перенаправлена.";
            tmp=Path.Combine(folder,".nr-"+Guid.NewGuid().ToString("N")+".dll");
            File.Copy(model,tmp,false);
            if(!Verified(tmp,card))return "DLSS 5 пропущен. Проверка копии не пройдена.";
            File.Move(tmp,dest);
            tmp=null;
            return "Модель "+label+" установлена. Включение в F10.";
        }catch(Exception){return "DLSS 5 пропущен. Проверь файл и доступ к dlss.";}
        finally{if(tmp!=null){try{File.Delete(tmp);}catch(Exception){}}}
    }
}
