using System;
using System.IO;
using System.Windows.Forms;
using System.Drawing;
using System.Threading;
using System.Threading.Tasks;

internal sealed class ProgressWindow:Form {
    static readonly Color bg=Color.FromArgb(22,22,24),fg=Color.FromArgb(250,249,247),
        muted=Color.FromArgb(185,184,184),orange=Color.FromArgb(255,146,47),card=Color.FromArgb(32,32,35);
    readonly Label message,count;
    readonly Button close,apply;
    readonly CheckBox[] checks=new CheckBox[3];
    readonly Button[] browse=new Button[3];
    readonly Label[] path=new Label[3];
    readonly Panel[] rows=new Panel[3];
    readonly ToolTip hint=new ToolTip();
    readonly string[] dirs={Patch.FindOfficial(),Patch.DefaultRoot,Patch.FindLmb()};
    sealed class InstallChoice:CheckBox {
        protected override void OnPaint(PaintEventArgs e){
            var g=e.Graphics;
            g.Clear(Parent.BackColor);
            int side=Height*7/10,top=(Height-side)/2;
            using(var fill=new SolidBrush(Checked?orange:card))g.FillRectangle(fill,1,top,side,side);
            using(var pen=new Pen(Checked?orange:muted))g.DrawRectangle(pen,1,top,side,side);
            g.SmoothingMode=System.Drawing.Drawing2D.SmoothingMode.AntiAlias;
            if(Checked)using(var pen=new Pen(bg,2))g.DrawLines(pen,new[]{new Point(4,top+side/2),new Point(side*2/5,top+side-4),new Point(side-2,top+4)});
            TextRenderer.DrawText(g,Text,Font,new Rectangle(side+4,0,Width-side-4,Height),Enabled?fg:muted,TextFormatFlags.VerticalCenter|TextFormatFlags.SingleLine);
            if(Focused&&ShowFocusCues)ControlPaint.DrawFocusRectangle(g,ClientRectangle);
        }
    }
    bool working;
    Label Caption(Control parent,string text,int x,int y,int w,int h,Font font,Color color){
        var label=new Label{Text=text,Bounds=new Rectangle(x,y,w,h),AutoEllipsis=true,Font=font,ForeColor=color,BackColor=Color.Transparent,TextAlign=ContentAlignment.MiddleLeft,UseMnemonic=false};
        parent.Controls.Add(label);return label;
    }
    Button ActionButton(Control parent,string title,int x,int y,int width,bool primary=false){
        var button=new Button{Text=title,Bounds=new Rectangle(x,y,width,36),FlatStyle=FlatStyle.Flat,
            BackColor=primary?orange:card,ForeColor=primary?bg:fg,Cursor=Cursors.Hand,Font=new Font("Segoe UI",10,FontStyle.Bold)};
        button.FlatAppearance.BorderColor=primary?orange:Color.FromArgb(72,72,76);
        parent.Controls.Add(button);return button;
    }
    string TargetName(int i){return i==0?"VODKA":i==1?"Americas Launcher":"LMB Launcher";}
    bool Ready(int i){return i==2?Patch.FitsLmb(dirs[i]):Patch.MatchesRelease(dirs[i],i==0);}
    void RefreshTargets(){
        int n=0;
        for(int i=0;i<3;i++){
            bool found=i==2?Patch.FoundLmb(dirs[i]):Patch.Found(dirs[i],i==0);
            bool ready=found&&Ready(i);
            checks[i].Text="  "+TargetName(i)+(ready?"   ·   "+(i==2?Patch.LmbVersion:PatchVersion.Number):found?"   ·   Пропущено":"");
            path[i].Text=ready?dirs[i].Replace(Patch.Local,"%LOCALAPPDATA%"):found?(i==2?"Нужна стандартная LMB 0.8.1":"Нужна VODKA "+PatchVersion.Number):"Укажи папку установки";
            hint.SetToolTip(path[i],dirs[i]);
            checks[i].Enabled=ready&&!working;
            if(!ready&&checks[i].Checked)checks[i].Checked=false;
            if(checks[i].Checked)n++;
            rows[i].BackColor=checks[i].Checked?Color.FromArgb(39,31,25):card;
            rows[i].Invalidate();
            browse[i].Enabled=!working;
        }
        count.Text=working?"Проверка…":"Выбрано "+n+" из 3";
        apply.Enabled=!working&&n>0;close.Enabled=!working;
    }
    void Choose(int i){
        using(var dialog=new FolderBrowserDialog{ShowNewFolderButton=false,Description=i==2?"Папка LMB с larp-launcher.exe и bin":i==0?
            "Папка с vodka-launcher.exe и vodka.exe":"Папка исходников Vodka в Americas Launcher (с .launcher-source)"}){
            if(Directory.Exists(dirs[i]))dialog.SelectedPath=dirs[i];
            if(dialog.ShowDialog(this)!=DialogResult.OK)return;
            string folder=dialog.SelectedPath;
            if(!(i==2?Patch.FoundLmb(folder):Patch.Found(folder,i==0))){message.Text="Папка не подходит. "+dialog.Description;return;}
            dirs[i]=folder;checks[i].Checked=Ready(i);RefreshTargets();
        }
    }
    internal ProgressWindow(){
        Icon=System.Drawing.Icon.ExtractAssociatedIcon(Application.ExecutablePath);
        Text=Patch.FullName;Font=new Font("Segoe UI",10);
        AutoScaleMode=AutoScaleMode.Dpi;AutoScaleDimensions=new SizeF(96,96);
        StartPosition=FormStartPosition.CenterScreen;ClientSize=new Size(550,522);
        MaximizeBox=false;FormBorderStyle=FormBorderStyle.FixedDialog;BackColor=bg;ForeColor=fg;
        var head=new Panel{Bounds=new Rectangle(0,0,550,66),BackColor=Color.FromArgb(35,29,25)};
        Controls.Add(head);
        head.Paint+=(s,e)=>{for(int j=0;j<3;j++)using(var pen=new Pen(Color.FromArgb(100+75*j,orange),5))
            e.Graphics.DrawLine(pen,24+j*8,43,32+j*8,23);};
        Caption(head,"VODKA PATCH",57,13,340,40,new Font("Bahnschrift",18,FontStyle.Bold),fg);
        Caption(head,PatchVersion.File,436,13,111,40,new Font("Consolas",11,FontStyle.Bold),orange);
        Caption(this,"Куда установить меню F9 и F10?",24,75,500,40,new Font("Segoe UI",13,FontStyle.Bold),fg);
        for(int n=0;n<3;n++){
            int i=n;
            var box=rows[i]=new Panel{Bounds=new Rectangle(24,120+i*80,502,70)};
            Controls.Add(box);
            var check=checks[i]=new InstallChoice{Bounds=new Rectangle(14,9,355,25),Text="  "+TargetName(i),
                Font=new Font("Segoe UI",11,FontStyle.Bold),ForeColor=fg,Cursor=Cursors.Hand,Checked=Ready(i)&&(i==2||!Patch.FitsLmb(dirs[2]))};
            box.Controls.Add(check);
            path[i]=Caption(box,"",44,35,342,24,new Font("Consolas",9),muted);
            browse[i]=ActionButton(box,"Папка…",394,17,94);
            browse[i].Click+=(s,e)=>Choose(i);
            check.CheckedChanged+=(s,e)=>RefreshTargets();
            box.Paint+=(s,e)=>{using(var pen=new Pen(check.Checked?Color.FromArgb(150,90,35):Color.FromArgb(66,66,69)))
                e.Graphics.DrawRectangle(pen,0,0,box.Width-1,box.Height-1);};
        }
        message=Caption(this,"Закрой игру и выбранные лаунчеры. В LMB при первой установке перенесутся пресеты и раскладка VODKA. При ошибке изменения откатятся.",24,358,500,89,Font,muted);
        count=Caption(this,"",24,460,215,36,Font,muted);
        close=ActionButton(this,"Закрыть",262,460,115);
        apply=ActionButton(this,"Установить",389,460,136,true);
        close.Click+=(s,e)=>Close();
        FormClosing+=(s,e)=>e.Cancel=working;
        apply.Click+=async(s,e)=>{
            working=true;RefreshTargets();message.ForeColor=muted;
            try{
                Action<string> log=t=>BeginInvoke((Action)(()=>message.Text=t));
                var official=checks[0].Checked?new Patch(dirs[0],Patch.Profile,log,true):null;
                var americas=checks[1].Checked?new Patch(dirs[1],Patch.Profile,log):null;
                string lmb=checks[2].Checked?dirs[2]:null;
                string result=await Task.Run(()=>Patch.ApplyAll(official,americas,official==null?null:Patch.ConfigAt(official.Root),lmb));
                message.Text=result;hint.SetToolTip(message,result);
            }catch(Exception error){
                try{Directory.CreateDirectory(Patch.Profile);File.WriteAllText(Path.Combine(Patch.Profile,"patch-error.log"),error.ToString());}catch(Exception){}
                message.Text=error.Message;message.ForeColor=orange;hint.SetToolTip(message,error.Message);
            }finally{working=false;RefreshTargets();}
        };
        RefreshTargets();
    }

    [STAThread] static int Main(string[] args){
        bool first;
        using(var mutex=new Mutex(true,@"Local\VodkaPC-Apply",out first)){
            if(!first)return 3;
            if(args.Length==1&&args[0]=="--apply"){
                try{new Patch(Patch.DefaultRoot,Patch.Profile,s=>{}).Apply();return 0;}
                catch(Exception e){Directory.CreateDirectory(Patch.Profile);File.WriteAllText(Path.Combine(Patch.Profile,"patch-error.log"),e.ToString());return 1;}
            }
            Application.EnableVisualStyles();Application.Run(new ProgressWindow());return 0;
        }
    }
}
