using System;
using System.IO;
using System.Globalization;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Input;

internal sealed partial class PanelWindow {
    bool embedded,dirty;
    Bounds frameExtent;
    PerfPanel framePerf;
    string lastPerf;
    void FrameMode(string message){
        var args=message.Split(' ');
        bool value=args.Length>1&&args[1]=="1";
        int w,h;
        if(value&&perf!=null&&args.Length==4&&int.TryParse(args[2],out w)&&int.TryParse(args[3],out h)
            &&w>=320&&h>=240&&w<=32768&&h<=32768){
            frameExtent=new Bounds{Right=w,Bottom=h};
        }else frameExtent=default(Bounds);
        Embed(value);
    }
    int seconds,pressed=-1;
    readonly TrialCard card=new TrialCard();
    readonly Stream pixels=Console.OpenStandardOutput();
    byte[] scratch;
    [DllImport("user32.dll")] static extern bool GetCursorPos(out Position p);
    [DllImport("user32.dll")] static extern short GetAsyncKeyState(int key);
    Position previous;
    void ClearFrame(){
        if(panel!=null)panel.FinishDrag();
        dirty=true;pressed=-1;last=Rect.Empty;
        Console.WriteLine("CLEAR");
    }
    void Embed(bool value){
        if(value==embedded)return;
        var view=(Viewbox)Content;
        if(value){
            BeginAnimation(OpacityProperty,null);closing=false;
            if(IsVisible)Hide();
            view.Child=null;
            if(perf!=null){
                framePerf=new PerfPanel();
                if(lastPerf!=null)framePerf.Receive(lastPerf);
            }
        }else{
            ClearFrame();seconds=0;
            framePerf=null;
            if(perf!=null&&lastPerf!=null)perf.Receive(lastPerf);
            view.Child=panel!=null?(UIElement)panel:perf;
        }
        embedded=value;dirty=true;last=Rect.Empty;pressed=-1;
        timer.Interval=TimeSpan.FromMilliseconds(value && panel!=null?16:90);
        if(requested)FollowGame();
    }
    internal static RenderTargetBitmap Raster(FrameworkElement element){
        int w=(int)element.Width,h=(int)element.Height;
        // An element detached from its Viewbox has no live presentation source.
        // Draw the current state explicitly, not the last retained WPF visual.
        var frame=new DrawingVisual();
        using(var dc=frame.RenderOpen()){
            if(element is SettingsPanel)((SettingsPanel)element).DrawFrame(dc);
            else if(element is PerfPanel)((PerfPanel)element).DrawFrame(dc);
            else if(element is TrialCard)((TrialCard)element).DrawFrame(dc);
            else throw new ArgumentException("Unknown panel", "element");
        }
        var bitmap=new RenderTargetBitmap(w,h,96,96,PixelFormats.Pbgra32);
        bitmap.Render(frame);return bitmap;
    }
    void PaintFrame(Position pos,Bounds bounds,Stream capture=null){
        int w=bounds.Right,h=bounds.Bottom;
        FrameworkElement element;
        Rect dest;
        if(perf!=null){var source=framePerf??perf;element=source;dest=source.Bounds(0,0,w,h);}
        else if(seconds>0){
            element=card;card.Update(seconds,panel.english);
            double f=Math.Min(1,Math.Min((w-24)/card.Width,(h-24)/card.Height));
            double cw=Math.Round(card.Width*f),ch=Math.Round(card.Height*f);
            dest=new Rect(Math.Floor((w-cw)/2),Math.Floor((h-ch)/2),cw,ch);
        }else{
            element=panel;dest=panel.GameBounds(0,0,w,h);
        }
        if(panel!=null&&capture==null)MouseInFrame(pos,dest,element);
        if(!dirty&&dest==last)return;
        if(seconds==0&&panel!=null)dest=panel.GameBounds(0,0,w,h);
        dirty=false;last=dest;
        var bitmap=Raster(element);
        int row=bitmap.PixelWidth*4,bytes=row*bitmap.PixelHeight;
        if(scratch==null||scratch.Length<bytes)scratch=new byte[bytes];
        bitmap.CopyPixels(scratch,row,0);
        Console.WriteLine(String.Format(CultureInfo.InvariantCulture,
            "PIXELS {0} {1} {2} {3} {4} {5} {6} {7}",bitmap.PixelWidth,bitmap.PixelHeight,
            (int)dest.X,(int)dest.Y,(int)dest.Width,(int)dest.Height,w,h));
        var channel=capture??pixels;
        Console.Out.Flush();channel.Write(scratch,0,bytes);channel.Flush();
    }
    [DllImport("user32.dll")] static extern int GetSystemMetrics(int index);
    internal static int LogicalButtons(int physical,bool swapped){
        return !swapped?physical:(physical&~6)|((physical&2)<<1)|((physical&4)>>1);
    }
    // Called only for an open F10 on the foreground game window.
    void MouseInFrame(Position origin,Rect dest,FrameworkElement element){
        Position point;
        if(!GetCursorPos(out point))return;
        int now=0;
        for(int vk=1;vk<=6;vk++)if(vk!=3&&(GetAsyncKeyState(vk)&0x8000)!=0)now|=1<<vk;
        now=LogicalButtons(now,GetSystemMetrics(23)!=0); // SM_SWAPBUTTON
        int down=now&~pressed;
        bool moved=pressed>=0&&(previous.X!=point.X||previous.Y!=point.Y);
        bool release=pressed>=0&&(pressed&2)!=0&&(now&2)==0;
        pressed=now;previous=point;
        var local=new Point(point.X-origin.X,point.Y-origin.Y);
        var p=new Point((local.X-dest.X)*element.Width/dest.Width,(local.Y-dest.Y)*element.Height/dest.Height);
        if(seconds!=0){
            if((down&2)!=0&&p.Y>=136&&p.Y<=180){
                if(p.X>=24&&p.X<222)panel.Send("REVERT");
                if(p.X>=234&&p.X<432)panel.Send("KEEP");
            }
            return;
        }
        if(panel.moving&&(moved||release)){
            panel.MoveTo(point.X,point.Y);dirty=true;
        }else if(moved&&(dest.Contains(local)||panel.sizing)){
            panel.PointerMove(p,point.X);dirty=true;
        }
        if(down!=0&&dest.Contains(local)){
            var button=(down&2)!=0?MouseButton.Left:(down&4)!=0?MouseButton.Right:
                (down&16)!=0?MouseButton.Middle:(down&32)!=0?MouseButton.XButton1:MouseButton.XButton2;
            panel.PointerDown(p,point.X,button,true,point.Y);dirty=true;
        }
        if(release){panel.FinishDrag();dirty=true;}
    }
}

internal sealed class TrialCard:FrameworkElement {
    int time;bool en;
    internal TrialCard(){Width=456;Height=204;}
    internal void Update(int value,bool english){
        if(value==time&&en==english)return;
        time=value;en=english;InvalidateVisual();
    }
    static void Label(DrawingContext dc,string text,int x,int y,int size,Brush ink){
        var t=new FormattedText(text,CultureInfo.InvariantCulture,FlowDirection.LeftToRight,
            new Typeface(new FontFamily("Segoe UI"),FontStyles.Normal,FontWeights.SemiBold,FontStretches.Normal),size,ink,1);
        dc.DrawText(t,new Point(x,y));
    }
    protected override void OnRender(DrawingContext dc){
        DrawFrame(dc);
    }
    internal void DrawFrame(DrawingContext dc){
        var accent=new SolidColorBrush(Color.FromRgb(255,146,47));
        var dark=new SolidColorBrush(Color.FromRgb(32,32,35));
        var edge=new SolidColorBrush(Color.FromArgb(38,255,255,255));
        dc.DrawRoundedRectangle(dark,new Pen(edge,1),new Rect(1,1,454,202),16,16);
        Label(dc,en?"Keep fullscreen?":"Оставить полный экран?",24,18,24,Brushes.White);
        Label(dc,en?"Enter keeps this mode for future launches.":"Enter сохранит режим для следующих запусков.",24,60,16,Brushes.Gainsboro);
        Label(dc,en?"Borderless in "+time+" s":"Возврат без рамки через "+time+" с",24,88,16,accent);
        dc.DrawRectangle(edge,null,new Rect(24,118,408,4));
        dc.DrawRectangle(accent,null,new Rect(24,118,408*time/15.0,4));
        dc.DrawRoundedRectangle(edge,null,new Rect(24,136,198,44),8,8);
        dc.DrawRoundedRectangle(accent,null,new Rect(234,136,198,44),8,8);
        Label(dc,en?"Esc    Revert":"Esc    Вернуться",65,147,16,Brushes.White);
        Label(dc,en?"Enter    Keep":"Enter    Оставить",270,147,16,dark);
    }
}
