using System;
using System.Windows;
using System.Windows.Media;

internal sealed class Advisor {
    internal readonly string Title,Detail,Tip;
    internal readonly bool Pressure;
    Advisor(string title,string detail,string tip,bool pressure=false){
        Title=title;Detail=detail;Tip=tip;Pressure=pressure;
    }
    internal static Advisor Read(string packet,bool en){
        string[] fields=(packet??"").Split('/');
        Func<int,string> value=i=>fields.Length>i?fields[i]:"";
        Func<string,string,string> word=(ru,eng)=>en?eng:ru;
        string n=en?value(1):value(1).Replace('.',',');
        switch(value(0)){
            case "gpu":return new Advisor(word("Видеокарта","GPU"),word("Загрузка ","Busy ")+n+"%",
                value(2)=="upscale"?word("Включи масштабирование DLSS, FSR или XeSS.","Enable DLSS, FSR or XeSS upscaling."):
                value(2)=="nr"?word("Попробуй отключить нейрорендеринг DLSS 5.","Try turning off DLSS 5 Neural Rendering."):
                value(2)=="fg"?word("Попробуй включить генерацию кадров.","Try enabling frame generation."):
                word("Попробуй снизить качество DLSS на ступень.","Try a lower upscaling mode or resolution."));
            case "cpu":return new Advisor(word("Процессор","CPU"),word("Загрузка GPU ","GPU busy ")+n+"%",
                value(2)=="0"&&value(3)=="0"?word("Для генерации кадров сначала включи масштабирование.","Enable upscaling before frame generation."):
                value(2)=="1"?word("Попробуй закрыть фоновые приложения.","Try closing background applications."):
                word("Попробуй включить генерацию кадров.","Try enabling frame generation."));
            case "cap":return new Advisor(word("Лимит игры","Frame cap"),n+" FPS",
                n=="120"?word("Игра достигла заданного лимита кадров.","The game has reached its frame cap."):
                word("Лимит кадров можно поднять в F10.","Raise the frame cap in F10 if desired."));
            case "shaders":return new Advisor(word("Компиляция шейдеров","Compiling shaders"),
                en?n+" left":"Осталось "+n,word("Дождись завершения компиляции.","Wait for shader compilation to finish."));
            case "vram":return new Advisor(word("Видеопамять","VRAM"),
                n=="-"?word("Мало места","Under pressure"):en?n+" of "+value(2)+" GB":n+" из "+value(2).Replace('.',',')+" ГБ",
                value(3)=="upscale"?word("Включи масштабирование, чтобы снизить расход видеопамяти.","Enable upscaling to reduce video memory use."):
                value(3)=="nr"?word("Попробуй отключить нейрорендеринг DLSS 5.","Try turning off DLSS 5 Neural Rendering."):
                value(3)=="rr"?word("Попробуй отключить реконструкцию лучей.","Try turning off Ray Reconstruction."):
                word("Снизь детализацию текстур на один уровень.","Lower texture detail by one level."),true);
            case "shared":
            case "commit":return new Advisor(value(0)=="shared"?word("Общая память GPU","Shared GPU memory"):
                word("ОЗУ и файл подкачки","RAM and page file"),en?n+" GB left":"Свободно "+n+" ГБ",
                word("Попробуй закрыть фоновые приложения.","Try closing background applications."),true);
            default:return new Advisor(word("Идёт замер","Measuring"),"—",word("Ожидаем данные от игры.","Waiting for a frame sample."));
        }
    }
}

internal sealed partial class PerfPanel {
    static readonly Brush caution=Ink(255,255,144,117);
    void DrawAdvisor(DrawingContext dc,Advisor a,int w,bool dismiss){
        var color=a.Pressure?caution:orange;
        dc.DrawRectangle(new LinearGradientBrush(Color.FromArgb(32,255,146,47),Color.FromArgb(70,22,22,24),0),null,new Rect(1,1,w-2,82));
        dc.DrawRoundedRectangle(color,null,new Rect(1,12,3,60),2,2);
        string heading=dismiss&&!persistent?(english?"PERFORMANCE ALERT":"ПРЕДУПРЕЖДЕНИЕ"):
            (english?"PERFORMANCE LIMIT":"ЧТО СДЕРЖИВАЕТ FPS");
        Label(dc,heading,17,18,11,bold,light,w-85);
        if(dismiss)Label(dc,english?"F11 · Hide":"F11 · Скрыть",w-17,18,12,bold,light,106,true);
        Label(dc,a.Title,17,40,16,bold,color,w-176);
        Label(dc,a.Detail,w-17,40,15,num,color,136,true);
        Label(dc,a.Tip,17,64,13,ui,white,w-34);
    }
}
