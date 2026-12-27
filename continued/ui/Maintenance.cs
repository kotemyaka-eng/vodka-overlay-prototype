using System;
using System.IO;
using System.Threading;
using System.Windows;
using System.Windows.Media;
using System.Globalization;

internal sealed partial class SettingsPanel {
    const int Service=8;
    static readonly int[] order={0,1,2,3,4,5,6,Service,7};
    internal ShaderScan report,scheduled;
    internal bool serviceConfirm;
    bool scanning,scanFailed;
    int serviceFocus;
    bool approve;
    static readonly Rect scanButton=new Rect(280,475,190,40),cleanButton=new Rect(482,475,256,40);
    Rect CancelBox {get{return new Rect(422,height/2+49,102,40);}}
    Rect YesBox {get{return new Rect(536,height/2+49,207,40);}}
    void CheckCache(){
        if(scanning||scheduled!=null)return;
        scanning=true;scanFailed=false;report=null;
        ThreadPool.QueueUserWorkItem(_=>{
            ShaderScan result=null;
            try{result=ShaderScan.Inspect(ShaderScan.Location());}catch(Exception){}
            Dispatcher.BeginInvoke((Action)(()=>{
                scanning=false;report=result;scanFailed=result==null;
                InvalidateVisual();ResizePanel();
            }));
        });
    }
    void ServiceSelect(int index){
        if(index==0)CheckCache();
        else if(scheduled!=null)scheduled=null;
        else if(report!=null&&report.Count>0){serviceConfirm=true;approve=false;}
        InvalidateVisual();
    }
    void ServiceReply(bool yes){
        if(yes&&serviceConfirm)scheduled=report;
        serviceConfirm=false;approve=false;InvalidateVisual();
    }
    void ServiceKey(int key){
        if(serviceConfirm){
            if((key&32)!=0)ServiceReply(false);
            else if((key&16)!=0)ServiceReply(approve);
            else if((key&15)!=0)approve=!approve;
        }else if((key&32)!=0)Send("CLOSE");
        else if((key&64)!=0)Go(6);
        else if((key&128)!=0)Go(7);
        else if((key&16)!=0)ServiceSelect(serviceFocus);
        else if((key&15)!=0)serviceFocus=1-serviceFocus;
        InvalidateVisual();
    }
    void ServiceClick(Point p){
        if(serviceConfirm){
            if(CancelBox.Contains(p)||YesBox.Contains(p))ServiceReply(YesBox.Contains(p));
        }else if(scanButton.Contains(p)||cleanButton.Contains(p)){
            serviceFocus=scanButton.Contains(p)?0:1;ServiceSelect(serviceFocus);
        }
    }
    string SpaceText(long bytes){
        if(bytes>0 && bytes<10737419)return "< 0"+L(",01 ГиБ",".01 GiB");
        return (bytes/1073741824d).ToString("F2",english?CultureInfo.InvariantCulture:Culture)+L(" ГиБ"," GiB");
    }
    void ServiceButton(DrawingContext dc,Rect b,string title,bool primary,bool focused,bool enabled){
        Box(dc,b.X,b.Y,b.Width,b.Height,primary&&enabled?accent:Paint("#FFFFFF",.06),6,focused?accent:line);
        Text(dc,title,b.X+4,b.Y,b.Width-8,b.Height,15,!enabled?dim:primary?ink:white,true,TextAlignment.Center);
    }
    void DrawService(DrawingContext dc){
        Text(dc,L("Обслуживание","Maintenance"),236,64,555,52,20,white,true);
        string[] labels={L("Можно освободить","Space to reclaim"),L("Кэш Vodka","Vodka cache"),
            L("Шейдеры","Shaders"),L("Графические конвейеры","Graphics pipelines"),
            L("Загрузка данных и изображения","Storage and images")};
        var s=report;
        long[] values=s==null?null:new[]{s.Bytes,s.Shaders+s.Pipelines+s.Other,s.Shaders,s.Pipelines,s.Other};
        for(int i=0;i<5;i++){
            int y=rowY+rowH*i;
            if(i==0)Box(dc,226,y,578,42,tint,10);else Box(dc,236,y+41,558,1,line);
            Text(dc,labels[i],236,y,393,42,Math.Min(18,size),i==0?white:soft,i==0);
            Text(dc,s==null?"—":SpaceText(values[i]),630,y,164,42,15,i==0?accent:white,true,TextAlignment.Right,false,"Bahnschrift");
        }
        string note=scheduled!=null?L("Очистка запланирована после выхода из игры.","Cleanup scheduled after the game exits."):
            scanning?L("Проверяем файлы кэша…","Checking cache files…"):
            scanFailed?L("Не удалось открыть папку кэша.","Cache folder unavailable."):
            s==null?L("Нажми «Проверить кэш», чтобы узнать объём.","Select Scan cache to see disk usage."):
            s.Errors>0?L("Проверены только доступные файлы.","Only accessible files were checked."):
            s.Count==0?L("Устаревших шейдеров VSH1 и VSH2 нет.","No legacy VSH1 or VSH2 shaders found."):
            L("Устаревшие шейдеры VSH1 и VSH2 уже входят в общий объём.","The total includes obsolete VSH1 and VSH2 shaders.");
        Text(dc,note,236,416,558,51,14,dim,false,TextAlignment.Left,true);
        ServiceButton(dc,scanButton,L("Проверить кэш","Scan cache"),false,serviceFocus==0,!scanning&&scheduled==null);
        ServiceButton(dc,cleanButton,scheduled==null?L("Очистить после выхода…","Clean up after exit…"):L("Отменить очистку","Cancel cleanup"),
            true,serviceFocus==1,s!=null&&s.Count>0);
    }
    void DrawServiceConfirm(DrawingContext dc){
        int y=height/2-114;
        Box(dc,0,0,PanelWidth,height,Paint("#000000",.55));
        Box(dc,285,y,480,228,ink,12,line);
        string amount=SpaceText(report.Bytes);
        Text(dc,L("Освободить "+amount+" после выхода?","Free "+amount+" after exit?"),309,y+12,432,42,20,white,true);
        Text(dc,L("Удалятся только шейдеры VSH1 и VSH2. Текущие шейдеры, графические конвейеры и сохранения останутся на месте.",
            "Only VSH1 and VSH2 shaders will be deleted. Current shaders, graphics pipelines and saves will stay in place."),309,y+54,432,61,15,soft,false,TextAlignment.Left,true);
        Text(dc,L("При возврате на старую версию игра соберёт шейдеры заново.",
            "An older version would need to rebuild these shaders."),309,y+115,432,43,15,dim,false,TextAlignment.Left,true);
        ServiceButton(dc,CancelBox,L("Отмена","Cancel"),false,!approve,true);
        ServiceButton(dc,YesBox,L("Очистить после выхода","Clean up after exit"),true,approve,true);
    }
}
