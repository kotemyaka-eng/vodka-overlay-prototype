using System;
using System.IO;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;

class PerfCheck {
    static void Check(bool v){if(!v)throw new Exception("F9 check failed");}
    static void Render(PerfPanel p,string name){
        var box=new Rect(0,0,p.Width,p.Height);
        p.Measure(box.Size);p.Arrange(box);p.UpdateLayout();
        var img=new RenderTargetBitmap((int)p.Width,(int)p.Height,96,96,PixelFormats.Pbgra32);
        img.Render(p);
        var pixel=new byte[4];img.CopyPixels(new Int32Rect(5,15,1,1),pixel,4,0);
        if(name=="notice23")Check(pixel[3]>=204&&pixel[3]<=220);
        else if(name=="notice23-bottom")Check(pixel[3]==0);
        else Check(pixel[3]==158);
        var enc=new PngBitmapEncoder();enc.Frames.Add(BitmapFrame.Create(img));
        using(var f=File.Create("sample/"+name+".png"))enc.Save(f);
    }
    [STAThread] static void Main(){
        var p=new PerfPanel();
        string sample="\tfps=30\tfg=91\tms=33.0\tRender=2560x1440 > 2560x1440\t1% low=24 fps   41.7 ms";
        Check(p.Receive("F9\t1\t100"+sample));
        Check(p.Bounds(0,0,2560,1440)==new Rect(1019,2,522,26));
        Render(p,"mini");
        Check(p.Receive("F9\t2\t100"+sample));
        Check(p.Bounds(0,0,2560,1440)==new Rect(1019,1412,522,26));
        Check(p.Receive("F9\t3\t100"+sample+"\tlimit=gpu/97/res\tgraph=37384f4050604550654445f0404150606550444550504453616766605055545d524941434548403f5056484343393141393f54434565664144a355484740\t0.1% low=19 fps   52.6 ms\tlongest=16 fps   62.4 ms\tGPU=97%  41 MB/frame\tCPU=25%  PC 36%\tVRAM=used 12.8  target 13.4 GB\tDXGI budget=15.0 GB\tRAM=27.4 GB"));
        Check(p.Bounds(0,0,2560,1440)==new Rect(2138,12,410,308));
        Check(p.Bounds(-1080,-417,1080,1920)==new Rect(-422,-405,410,308));
        Render(p,"full");
        string trace=new string('4',80)+"ff"+new string('5',80);
        Check(p.Receive("F9\t3\t100"+sample+"\tgraph="+trace+"\tlimit=cpu/68/0/1")&&p.Height==308);
        Render(p,"graph81");
        Check(Advisor.Read("gpu/97/res",false).Title=="Видеокарта");
        Check(Advisor.Read("cpu/68/1",true).Title=="CPU");
        Check(Advisor.Read("cpu/68/1",true).Tip.Contains("traffic")&&Advisor.Read("cpu/68/0/1",false).Tip.Contains("трафика"));
        Check(Advisor.Read("measure",false).Title=="Идёт замер");
        Check(Advisor.Read("vram/15.3/15.5/nr",false).Tip.Contains("DLSS 5"));
        Check(Advisor.Read("shaders/28",false).Detail=="Осталось 28");
        Check(Advisor.Read("cap/60",false).Detail=="60 FPS");
        Check(p.Receive("F9\t0\t100\tnotice=vram/15.3/15.5/textures")&&p.Height==84&&p.Width==440);
        Render(p,"notice23");
        Check(p.Receive("F9\t1\t100"+sample+"\tnotice=bar:cap/60")&&p.Height==114);
        Render(p,"notice23-top");
        Check(p.Receive("F9\t2\t100"+sample+"\tbuild=40/88\tnotice=shaders/48")&&p.Height==155);
        Render(p,"notice23-bottom");
        Check(p.Receive("F9\t3\t100"+sample+"\tlimit=cpu/68/1\tnotice=bar:cap/60")&&p.Height==308);
        Check(p.Receive("F9\t1\t100"+sample)&&p.Height==26);
        Console.WriteLine("OK Limiter, F11 warning, compact, full, progress and fallback conditions");
        Check(p.Receive("F9\t1\t125\tfps=132\tms=7.6\t1% low=103 fps 9.7 ms"));
        Check(p.Bounds(0,0,640,360).Width<=616);
        Render(p,"no-fg");
        Check(p.Receive("F9\t3\t100\tfps=-"));
        Render(p,"empty");
        string progress="\tbuild=86364/117623";
        string prefs=Path.Combine("sample","test-language.ini");
        File.WriteAllText(prefs,"0,3,2,0,1,1,0");
        p.Preferences=prefs;
        Check(p.Receive("F9\t0\t100"+progress));
        Check(p.Bounds(0,0,2560,1440)==new Rect(1076,12,408,37));Render(p,"building");
        Check(p.Receive("F9\t1\t100"+sample+progress));
        Check(p.Bounds(0,0,2560,1440)==new Rect(1019,2,522,67));Render(p,"building-top");
        Check(p.Receive("F9\t2\t100"+sample+progress));
        Check(p.Bounds(0,0,2560,1440)==new Rect(1019,1371,522,67));Render(p,"building-bottom");
        Check(p.Receive("F9\t3\t100"+sample+progress));
        Check(p.Bounds(0,0,2560,1440)==new Rect(2138,12,410,351));Render(p,"building-full");
        Check(p.Receive("F9\t3\t100"+sample+progress+"\tpressure=commit/2")&&p.Height==371);
        Render(p,"building-warning");
        Check(p.Receive("F9\t3\t100"+sample)&&p.Height==308);
        Check(!p.Receive("F9\t0\t100\tbuild=2/1"));
        string checking="\tbuild=3/7\tphase=Checking shader cache...\tmeter=0";
        string loading="\tbuild=87041/117623\tphase=Loading shaders from cache...\tmeter=1";
        string detail="\tdetail=Compiling missing shaders...";
        p=new PerfPanel{Preferences=prefs};
        Check(p.Receive("F9\t0\t100\tbuild=0/0\tphase=Checking the shader cache\tmeter=0")&&!p.ShowMeter&&p.Phase=="Проверка кэша шейдеров…");
        Check(p.Receive("F9\t0\t100"+progress+"\tphase=Loading shaders from the cache\tmeter=1\tdetail=Compiling missing shaders")&&p.Phase=="Загрузка из кэша"&&p.PhaseDetail=="Компиляция недостающих шейдеров");
        Check(p.Receive("F9\t0\t100"+progress+"\tphase=Finishing up\tmeter=1")&&p.Phase=="Завершение запуска");
        Check(p.Receive("F9\t0\t100"+checking)&&!p.ShowMeter&&p.Height==32&&p.Phase=="Проверка кэша шейдеров…");
        Render(p,"cache25");
        for(int mode=0;mode<=3;mode++){
            string start="F9\t"+mode+"\t100"+(mode==0?"":sample);
            int baseHeight=mode==0?0:mode==3?314:30;
            Check(p.Receive(start+loading+detail)&&p.ShowMeter&&p.Height==baseHeight+57);
            Check(p.Phase=="Загрузка из кэша"&&p.PhaseDetail=="Компиляция недостающих шейдеров");
            Render(p,"phase25-"+mode);
            Check(p.Receive(start+loading+"\tdetail=Building pipelines...\tpressure=commit/2"));
            Check(p.Height==baseHeight+77&&p.PhaseDetail=="Сборка конвейеров");
            if(mode==3)Render(p,"pressure25");
            Check(p.Receive(start+checking)&&!p.ShowMeter&&p.PhaseDetail==null&&p.Height==baseHeight+32);
        }
        Check(p.Receive("F9\t2\t100"+sample+loading+detail+"\tpressure=ram/2\tnotice=shaders/48"));
        Check(p.Bounds(0,0,2560,1440)==new Rect(1019,1243,522,195));
        Check(p.Receive("F9\t0\t100"+progress+"\tphase=Compiling shaders...\tmeter=1")&&p.Phase=="Компиляция шейдеров");
        Check(p.Receive("F9\t0\t100"+progress+"\tphase=Preparing pipelines...\tmeter=1")&&p.Phase=="Подготовка конвейеров");
        Check(p.Receive("F9\t0\t100"+progress+"\tphase=Finishing startup...\tmeter=1")&&p.Phase=="Завершение запуска");
        File.WriteAllText(prefs,"0,3,2,0,1,1,1");
        p=new PerfPanel{Preferences=prefs};
        Check(p.Receive("F9\t0\t100\tbuild=117623/117623\tpressure=ram/3"));Render(p,"building-en");
        Check(p.Receive("F9\t0\t100\tbuild=0/0")&&!p.ShowMeter);Render(p,"building-zero");
        Check(p.Receive("F9\t0\t100"+loading+detail)&&p.Phase=="Loading shaders from cache"&&p.PhaseDetail=="Compiling missing shaders");
        Render(p,"phase25-en");
        Check(p.Receive("F9\t0\t100"+checking)&&!p.ShowMeter&&p.Phase=="Checking shader cache…");
        Check(p.Receive("F9\t0\t100"+progress+"\tphase=Building pipelines...\tmeter=1")&&p.Phase=="Building pipelines");
        Console.WriteLine("OK F9 startup phases, meter visibility, secondary task, pressure and alerts in all layouts");
        Console.WriteLine("OK F9 metrics, progress in all modes, warnings, locale, zero and invalid totals");
    }
}
