using System;
using System.Diagnostics;
using System.IO;
using System.Text;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Media.Imaging;
using System.Windows.Threading;
using System.Runtime.InteropServices;
using System.Threading;
using System.Management;
using System.Collections.Generic;

internal sealed partial class PanelWindow:Window {
    [StructLayout(LayoutKind.Sequential)] struct Bounds {public int X,Y,Right,Bottom;}
    [StructLayout(LayoutKind.Sequential)] struct Position {public int X,Y;}
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr hwnd,out uint pid);
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr hwnd,out Bounds box);
    [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr hwnd,ref Position pos);
    [DllImport("user32.dll")] static extern int GetWindowLong(IntPtr hwnd,int field);
    [DllImport("user32.dll")] static extern int SetWindowLong(IntPtr hwnd,int field,int value);
    [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr hwnd,IntPtr order,int x,int y,int width,int height,uint flags);
    [DllImport("user32.dll")] static extern bool SetProcessDpiAwarenessContext(IntPtr dpi);

    readonly int parent;
    readonly SettingsPanel panel;
    readonly PerfPanel perf;
    readonly DispatcherTimer timer;
    IntPtr handle;
    bool requested,closing;
    Rect last=Rect.Empty;
    internal static readonly string Folder=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"VodkaPC-Continued");
    static void WriteLog(string s){
        try{Directory.CreateDirectory(Folder);File.WriteAllText(Path.Combine(Folder,"menu-error.log"),s);}catch(IOException){}
    }
    PanelWindow(int pid,bool performance){
        parent=pid;
        WindowStyle=WindowStyle.None;ShowActivated=false;ShowInTaskbar=false;
        AllowsTransparency=true;Background=Brushes.Transparent;ResizeMode=ResizeMode.NoResize;
        WindowStartupLocation=WindowStartupLocation.Manual;Topmost=true;Focusable=false;
        Title="Vodka Continued · Настройки";
        if(performance){
            Title="Vodka Continued · F9";
            perf=new PerfPanel();
            Content=new Viewbox{Child=perf,Stretch=Stretch.Fill};
        }else{
            panel=new SettingsPanel(Path.Combine(Folder,"ui.ini"));
            panel.Send=command=>{Console.WriteLine(command);Console.Out.Flush();};
            panel.ResizePanel=ScheduleSize;
            Content=new Viewbox{Child=panel,Stretch=Stretch.Fill};
        }
        SourceInitialized+=(s,e)=>{
            handle=new WindowInteropHelper(this).Handle;
            SetWindowLong(handle,-20,GetWindowLong(handle,-20)|0x08000000|0x80|(performance?0x20:0));
            HwndSource.FromHwnd(handle).AddHook(RejectActivation);
        };
        timer=new DispatcherTimer{Interval=TimeSpan.FromMilliseconds(90)};
        timer.Tick+=(s,e)=>FollowGame();
        if(performance)return;
        var gpu=new Thread(()=>{
            string cpu="—",video="—",ram="—",vram="—";
            try{
                using(var query=new ManagementObjectSearcher("SELECT Name FROM Win32_Processor")){
                    var name=query.Get().Cast<ManagementObject>().Select(m=>Convert.ToString(m["Name"])).FirstOrDefault();
                    if(!String.IsNullOrEmpty(name))cpu=System.Text.RegularExpressions.Regex.Replace(
                        name.Replace("(R)","").Replace("(TM)","").Replace("Intel ","").Replace("AMD ","").Split('@')[0],@"\s+"," ").Trim();
                }
            }catch(Exception){}
            try{
                using(var query=new ManagementObjectSearcher("SELECT Capacity FROM Win32_PhysicalMemory")){
                    var bytes=query.Get().Cast<ManagementObject>().Sum(m=>Convert.ToDouble(m["Capacity"]));
                    if(bytes>0)ram=(bytes/1073741824d).ToString("0.#");
                }
            }catch(Exception){}
            try{
                using(var query=new ManagementObjectSearcher("SELECT Name FROM Win32_VideoController")){
                    var names=query.Get().Cast<ManagementObject>().Select(m=>Convert.ToString(m["Name"]));
                    var name=names.FirstOrDefault(n=>n.Contains("RTX"))??names.FirstOrDefault();
                    if(name!=null){
                        video=name.Replace("NVIDIA ","");
                        using(var adapters=Microsoft.Win32.Registry.LocalMachine.OpenSubKey(@"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}")){
                            if(adapters!=null)foreach(string key in adapters.GetSubKeyNames().Where(k=>k.Length==4&&k.All(Char.IsDigit))){
                                using(var card=adapters.OpenSubKey(key)){
                                    if(card==null||!String.Equals(name,card.GetValue("DriverDesc") as string,StringComparison.OrdinalIgnoreCase))continue;
                                    var bytes=card.GetValue("HardwareInformation.qwMemorySize");
                                    if(bytes is long&&(long)bytes>0)vram=Math.Round((long)bytes/1073741824d).ToString("0");
                                }
                            }
                        }
                    }
                }
            }catch(Exception){}
            Dispatcher.BeginInvoke((Action)(()=>{panel.gpu=video;panel.vram=vram;panel.cpu=cpu;panel.ram=ram;panel.InvalidateVisual();dirty=true;}));
        }){IsBackground=true};
        gpu.Start();
    }
    static IntPtr RejectActivation(IntPtr hwnd,int msg,IntPtr wp,IntPtr lp,ref bool handled){
        if(msg==0x21){handled=true;return new IntPtr(3);}
        return IntPtr.Zero;
    }
    void Fade(bool visible){
        closing=!visible;
        var animation=new DoubleAnimation(visible?1:0,TimeSpan.FromMilliseconds(panel.motion?145:0));
        if(!visible)animation.Completed+=(s,e)=>{if(closing)Hide();};
        BeginAnimation(OpacityProperty,animation);
    }
    bool pendingSize;
    void ScheduleSize(){
        if(embedded){dirty=true;return;}
        if(pendingSize)return;
        pendingSize=true;
        CompositionTarget.Rendering+=SizeOnFrame;
    }
    void SizeOnFrame(object sender,EventArgs e){
        CompositionTarget.Rendering-=SizeOnFrame;
        pendingSize=false;
        FollowGame();
    }
    void FollowGame(){
        if(!requested)return;
        // Embedded F9 is already clipped by the game. Its surface size comes
        // from the swap chain, even while Windows is handing off focus.
        if(embedded&&framePerf!=null&&frameExtent.Right>0&&lastPerf!=null){
            PaintFrame(new Position(),frameExtent);
            return;
        }
        uint pid;
        IntPtr active=GetForegroundWindow();GetWindowThreadProcessId(active,out pid);
        Bounds box;var pos=new Position();
        if(pid!=parent||!GetClientRect(active,out box)||!ClientToScreen(active,ref pos)||box.Right<320||box.Bottom<240){
            if(panel!=null&&panel.moving)panel.FinishDrag();
            if(embedded){dirty=true;pressed=-1;return;}
            if(IsVisible)Hide();last=Rect.Empty;return;
        }
        if(embedded){PaintFrame(pos,box);return;}
        Rect dest;
        if(perf!=null)dest=perf.Bounds(pos.X,pos.Y,box.Right,box.Bottom);
        else{
            dest=panel.GameBounds(pos.X,pos.Y,box.Right,box.Bottom);
        }
        bool first=!IsVisible;
        if(first){
            BeginAnimation(OpacityProperty,null);Opacity=0;
            Left=dest.X;Top=dest.Y;Width=dest.Width;Height=dest.Height;
            Show();
        }
        if(first||last!=dest){
            SetWindowPos(handle,new IntPtr(-1),(int)dest.X,(int)dest.Y,(int)dest.Width,(int)dest.Height,0x10);
            last=dest;
        }
        if(perf!=null)Opacity=1;
        else if(first||closing)Fade(true);
    }
    void Dispatch(string message){
        if(panel!=null&&message=="HIDE"){
            panel.FinishDrag();panel.ReleaseMouseCapture();
        }
        if(message.StartsWith("INFRAME ")){FrameMode(message);return;}
        if(message.StartsWith("TRIAL ")){
            seconds=int.Parse(message.Substring(6));dirty=true;pressed=-1;
            return;
        }
        if(message=="HIDE"&&embedded){
            requested=false;timer.Stop();ClearFrame();return;
        }
        if(embedded)dirty=true;
        if(perf!=null){
            if(message=="HIDE"){requested=false;timer.Stop();Hide();}
            else if((framePerf??perf).Receive(message)){lastPerf=message;requested=true;timer.Start();FollowGame();}
            return;
        }
        if(message=="SHOW"){panel.Receive(message);requested=true;pressed=-1;timer.Start();FollowGame();}
        else if(message=="HIDE"){requested=false;timer.Stop();if(IsVisible)Fade(false);}
        else panel.Receive(message);
    }
    void Read(){
        try {
            string line;
            while((line=Console.ReadLine())!=null){
                var packet=new List<string>{line};
                if(line.StartsWith("BEGIN\t")){
                    while((line=Console.ReadLine())!=null){packet.Add(line);if(line=="END")break;}
                }
                Dispatcher.Invoke((Action)(()=>{foreach(var m in packet)Dispatch(m);}));
            }
        }catch(Exception e){WriteLog(e.ToString());}
        ShaderScan approved=null;
        Dispatcher.Invoke((Action)(()=>{
            if(panel!=null){panel.FinishDrag();approved=panel.scheduled;}
            requested=false;timer.Stop();Hide();
        }));
        if(approved!=null){
            try{
                // EOF can also mean the panel channel closed during play.
                // Never start work unless the parent has actually exited.
                if(ParentExited()){
                    long bytes=approved.RemoveApproved(ShaderScan.RunnerOpen);
                    Directory.CreateDirectory(Folder);
                    File.WriteAllText(Path.Combine(Folder,"cleanup.log"),DateTime.Now.ToString("s")+" bytes="+bytes+" errors="+approved.Errors);
                }
            }catch(Exception e){WriteLog(e.ToString());}
        }
        Dispatcher.BeginInvoke((Action)(()=>Application.Current.Shutdown()));
    }
    bool ParentExited(){
        try{using(var game=Process.GetProcessById(parent))return game.WaitForExit(5000);}
        catch(ArgumentException){return true;}
    }
    [STAThread] static int Main(string[] args){
        try{
            bool performance=args.Length==2 && args[1]=="--perf";
            int pid;if((args.Length!=1&&!performance)||!int.TryParse(args[0],out pid))return 2;
            Console.SetIn(new StreamReader(Console.OpenStandardInput(),new UTF8Encoding(false)));
            Console.SetOut(new StreamWriter(Console.OpenStandardOutput(),new UTF8Encoding(false)){AutoFlush=true});
            SetProcessDpiAwarenessContext(new IntPtr(-4));
            var app=new Application{ShutdownMode=ShutdownMode.OnExplicitShutdown};
            var w=new PanelWindow(pid,performance);
            var thread=new Thread(w.Read){IsBackground=true};
            app.Startup+=(s,e)=>thread.Start();
            return app.Run();
        }catch(Exception e){Console.Error.WriteLine(e);WriteLog(e.ToString());return 1;}
    }
}
