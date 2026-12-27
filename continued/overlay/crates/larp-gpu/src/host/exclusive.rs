//! Experimental fullscreen. The frame thread drains existing GPU work and
//! posts a request. Only the HWND owner changes DXGI state, without holding
//! either the presenter lock or the mailbox lock across a window callback.
use super::*;
use std::sync::atomic::AtomicU8;
use std::time::{Duration,Instant};

const OFF:u8=0;
const TEST:u8=1;
const KEEP:u8=2;
static REQUEST:AtomicU8=AtomicU8::new(OFF);
static ACTIVE:AtomicBool=AtomicBool::new(false);
static CHANGING:AtomicBool=AtomicBool::new(false);
static FAILED:AtomicBool=AtomicBool::new(false);
static DISPLAYED:AtomicBool=AtomicBool::new(false);
static BOOT:AtomicBool=AtomicBool::new(false);

fn marker()->Option<std::path::PathBuf>{
    Some(std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("VodkaPC-Continued").join("exclusive.on"))
}
fn forget(){
    if !cfg!(test) && let Some(file)=marker(){let _=std::fs::remove_file(file);}
}
pub(super) fn saved()->bool {
    !cfg!(test) && marker().is_some_and(|p|std::fs::read_to_string(p).ok().as_deref()==Some("confirmed"))
}
pub(super) fn startup(borderless:bool){
    if !borderless || !saved(){return}
    BOOT.store(true,Ordering::Release);
    REQUEST.store(KEEP,Ordering::Release);
}
pub fn active()->bool{ACTIVE.load(Ordering::Acquire)}
pub fn requested()->bool{REQUEST.load(Ordering::Acquire)!=OFF}
pub fn ready()->bool{active() && DISPLAYED.load(Ordering::Acquire)}
pub fn failed()->bool{FAILED.swap(false,Ordering::AcqRel)}
pub fn begin(){
    BOOT.store(false,Ordering::Release);
    FAILED.store(false,Ordering::Release);
    DISPLAYED.store(false,Ordering::Release);
    REQUEST.store(TEST,Ordering::Release);
    ask_display_mode(true);
}
pub fn confirm()->bool{
    if !ready() || REQUEST.compare_exchange(TEST,KEEP,Ordering::AcqRel,Ordering::Acquire).is_err(){return false}
    if cfg!(test){return true}
    let saved=marker().is_some_and(|path| std::fs::create_dir_all(path.parent().unwrap()).is_ok()
        && std::fs::write(path,"confirmed").is_ok());
    if !saved || !requested(){cancel();return false}
    true
}
pub fn cancel(){
    REQUEST.store(OFF,Ordering::Release);
    forget();
    ask_display_mode(true);
}
pub fn disable(){
    BOOT.store(false,Ordering::Release);
    REQUEST.store(OFF,Ordering::Release);
    forget();
}
pub(super) fn switching()->bool{active()||CHANGING.load(Ordering::Acquire)}
pub(crate) fn abort(){
    FAILED.store(true,Ordering::Release);
    disable();
}
pub(super) fn presented(result:windows::core::HRESULT){
    if active(){
        if result.is_err(){abort()}
        else if result.0==0 {DISPLAYED.store(true,Ordering::Release)}
    }
}

fn state(chain:&IDXGISwapChain3)->windows::core::Result<bool>{
    let mut full=windows::core::BOOL::default();
    // SAFETY: local BOOL and no requested output pointer.
    unsafe {chain.GetFullscreenState(Some(&mut full),None)?;}
    Ok(full.as_bool())
}
fn invalidate(){
    settle_now(WHY_SYNC);
    invalidate_target_views();
    crate::dlssfg::before_resize();
    crate::framewarp::before_resize();
}
use std::sync::mpsc::{self,Receiver,Sender,TryRecvError};
use windows::Win32::System::Threading::GetCurrentThreadId;
pub(super) const WM_EXCLUSIVE:u32=WM_APP+0x4d;
const DISPATCH_LIMIT:Duration=Duration::from_secs(2);
static SERIAL:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(1);

struct Switch {
    chain:IDXGISwapChain3,
    width:u32,
    height:u32,
    format:DXGI_FORMAT,
    count:u32,
    flags:DXGI_SWAP_CHAIN_FLAG,
    enter:bool,
}
impl Switch {
    fn apply(&self,full:bool)->windows::core::Result<()>{
        tracing::info!(full,"exclusive: setting DXGI state on window owner");
        // SAFETY: this window owns the chain, outstanding presentations were
        // drained before posting, and no new Present can start until completion.
        unsafe {
            self.chain.SetFullscreenState(full,None::<&IDXGIOutput>)?;
            self.chain.ResizeBuffers(self.count,self.width,self.height,self.format,self.flags)?;
        }
        if state(&self.chain)?!=full {
            return Err(windows::core::Error::from_hresult(windows::Win32::Foundation::E_FAIL))
        }
        crate::hdr::apply_swap_chain(&self.chain,self.format);
        Ok(())
    }
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Outcome { Applied(bool), NotStarted, Reverted, Retry }
struct Message<T>{id:usize,window:usize,owner:u32,queued:Instant,task:T,reply:Sender<Outcome>}
struct Ticket {id:usize,queued:Instant,rx:Receiver<Outcome>}
type Mailbox<T>=Mutex<Option<Message<T>>>;
static MAIL:Mailbox<Switch>=Mutex::new(None);

fn enqueue<T>(mail:&Mailbox<T>,task:T,window:usize,owner:u32,now:Instant)->Option<Ticket>{
    let mut slot=mail.lock().unwrap_or_else(|e|e.into_inner());
    if slot.is_some()||owner==0{return None}
    let id=SERIAL.fetch_add(1,Ordering::Relaxed);
    let (reply,rx)=mpsc::channel();
    *slot=Some(Message{id,window,owner,queued:now,task,reply});
    Some(Ticket{id,queued:now,rx})
}
fn take<T>(mail:&Mailbox<T>,id:usize,owner:Option<(usize,u32)>)->Option<Message<T>>{
    let mut slot=mail.lock().unwrap_or_else(|e|e.into_inner());
    if slot.as_ref().is_some_and(|job|job.id==id && owner.is_none_or(|o|o==(job.window,job.owner))){
        slot.take()
    }else{None}
}
impl Ticket {
    fn poll<T>(&self,mail:&Mailbox<T>,now:Instant)->Option<Outcome>{
        match self.rx.try_recv() {
            Ok(result)=>Some(result),
            Err(TryRecvError::Disconnected)=>Some(Outcome::Retry),
            Err(TryRecvError::Empty)=>{
                // Never race an in-progress resize. Only an unclaimed message
                // can be cancelled by the render thread.
                if now.duration_since(self.queued)>=DISPATCH_LIMIT && take(mail,self.id,None).is_some(){
                    Some(Outcome::NotStarted)
                }else{None}
            }
        }
    }
}

fn post(p:&Presenter,enter:bool)->Option<Ticket>{
    invalidate();
    let task=Switch{chain:p.swap_chain.clone(),width:p.width,height:p.height,format:p.format,
        count:buffers(),flags:swap_chain_flags(),enter};
    // SAFETY: the private message contains an integer serial only. No raw
    // pointer or resource ownership is passed through the message queue.
    let owner=unsafe{GetWindowThreadProcessId(p.hwnd,None)};
    let ticket=enqueue(&MAIL,task,p.hwnd.0 as usize,owner,Instant::now())?;
    if let Err(e)=unsafe{PostMessageW(Some(p.hwnd),WM_EXCLUSIVE,WPARAM(ticket.id),LPARAM(0))}{
        tracing::warn!(error=%e,"exclusive: could not post mode request");
        take(&MAIL,ticket.id,None);
        return None
    }
    tracing::info!(enter,id=ticket.id,owner,"exclusive: posted mode request");
    Some(ticket)
}

pub(super) fn dispatch(hwnd:HWND,id:usize){
    // SAFETY: Win32 supplies this procedure on the owner of the window.
    let current=unsafe{GetCurrentThreadId()};
    let Some(job)=take(&MAIL,id,Some((hwnd.0 as usize,current))) else{return};
    let task=job.task;
    let focused=||unsafe{GetForegroundWindow()==hwnd&&!IsIconic(hwnd).as_bool()};
    let enter=task.enter;
    let result=if enter&&(!requested()||!focused()||job.queued.elapsed()>=DISPATCH_LIMIT){
        Outcome::NotStarted
    }else{
        let change=task.apply(enter);
        if change.is_ok() && (!enter||(requested()&&focused())){
            Outcome::Applied(enter)
        }else{
            tracing::warn!(?change,enter,"exclusive: returning to windowed DXGI state");
            match task.apply(false) {
                Ok(())=>Outcome::Reverted,
                Err(e)=>{tracing::warn!(error=%e,"exclusive: could not restore buffers");Outcome::Retry}
            }
        }
    };
    drop(task);
    tracing::info!(id,?result,"exclusive: owner finished mode request");
    let _=job.reply.send(result);
}

#[derive(Default)]
pub(super) struct Monitor {
    boot_at: Option<Instant>,
    resume: Option<Instant>,
    ticket: Option<Ticket>,
    repair:bool,
}
impl Monitor {
    fn finish(&mut self,p:&Presenter,outcome:Outcome)->bool{
        self.repair=outcome==Outcome::Retry;
        let next=match outcome {
            Outcome::Applied(enabled)=>enabled,
            Outcome::NotStarted=>{
                tracing::warn!("exclusive: mode request not accepted by window");
                abort();active()
            },
            Outcome::Reverted|Outcome::Retry=>{abort();false}
        };
        ACTIVE.store(next,Ordering::Release);
        CHANGING.store(false,Ordering::Release);
        if !next {
            if !requested(){self.boot_at=None;}
            crate::desktop::clear_all();
            if DISPLAY_ASKED.load(Ordering::Acquire)==ASKED_WINDOWED {ask_display_mode(false);}
            else {post_refit(p.hwnd);}
        }
        !self.repair
    }
    pub(super) fn update(&mut self,p:&Presenter)->bool {
        if self.ticket.is_none()&&!requested()&&!active()&&!self.repair{return true}
        let now=Instant::now();
        if let Some(ticket)=&self.ticket {
            let Some(result)=ticket.poll(&MAIL,now) else{return false};
            self.ticket=None;
            return self.finish(p,result)
        }
        let focused=unsafe{GetForegroundWindow()==p.hwnd&&!IsIconic(p.hwnd).as_bool()};
        if !focused {
            self.resume=Some(now+Duration::from_millis(500));
            if REQUEST.load(Ordering::Acquire)==TEST {abort();}
        }
        let framed=WINDOWED.lock().unwrap_or_else(|e|e.into_inner()).is_none();
        let wanted=requested()&&focused&&!framed&&self.resume.is_none_or(|t|t<=now);
        if !self.repair && wanted==active() {
            if wanted && self.boot_at.is_some_and(|t|now.duration_since(t)>=Duration::from_secs(3)) {
                if ready() && requested(){
                    if let Some(path)=marker(){let _=std::fs::write(path,"confirmed");}
                    self.boot_at=None;
                }else{abort();}
            }
            return true
        }
        let enter=wanted && requested() && !self.repair;
        if enter && BOOT.swap(false,Ordering::AcqRel) {
            forget();
            self.boot_at=Some(now);
        }
        CHANGING.store(true,Ordering::Release);
        DISPLAYED.store(false,Ordering::Release);
        self.ticket=post(p,enter);
        if self.ticket.is_none(){
            return self.finish(p,if self.repair{Outcome::Retry}else{Outcome::NotStarted})
        }
        // Return to the game. Its main thread can now pump window messages.
        false
    }
}
impl Drop for Presenter {
    fn drop(&mut self){
        if let Some(ticket)=self.fullscreen.ticket.take(){take(&MAIL,ticket.id,None);}
        if active() && !CHANGING.load(Ordering::Acquire) {
            // SAFETY: never call DXGI's window transition from a foreign thread.
            unsafe {
                if GetCurrentThreadId()==GetWindowThreadProcessId(self.hwnd,None) {
                    let _=self.swap_chain.SetFullscreenState(false,None::<&IDXGIOutput>);
                }
            }
        }
        ACTIVE.store(false,Ordering::Release);
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    #[ignore="Win32 message-only window; run in a separate process"]
    fn exclusive_handoff_uses_the_real_window_queue(){
        static BOX:Mailbox<bool>=Mutex::new(None);
        extern "system" fn receive(hwnd:HWND,msg:u32,wp:WPARAM,lp:LPARAM)->LRESULT{
            if msg==WM_EXCLUSIVE {
                let owner=unsafe{GetCurrentThreadId()};
                if let Some(job)=take(&BOX,wp.0,Some((hwnd.0 as usize,owner))){
                    let _=job.reply.send(Outcome::Applied(job.task));
                }
                return LRESULT(0)
            }
            unsafe{DefWindowProcW(hwnd,msg,wp,lp)}
        }
        let name=w!("VodkaTestMessageQueue151");
        // No screen surface. The owner deliberately does not pump until
        // the frame thread returns from the first simulated present.
        unsafe {
            let instance=GetModuleHandleW(None).unwrap();
            let class=WNDCLASSEXW{cbSize:size_of::<WNDCLASSEXW>() as u32,lpfnWndProc:Some(receive),
                hInstance:instance.into(),lpszClassName:name,..Default::default()};
            assert_ne!(RegisterClassExW(&class),0);
            let hwnd=CreateWindowExW(WINDOW_EX_STYLE(0),name,name,WINDOW_STYLE(0),0,0,0,0,
                Some(HWND_MESSAGE),None,Some(instance.into()),None).unwrap();
            let h=hwnd.0 as usize;
            let owner=GetCurrentThreadId();
            for enter in [true,false] {
                let ticket=std::thread::spawn(move||{
                    let target=HWND(h as *mut std::ffi::c_void);
                    assert_ne!(GetCurrentThreadId(),owner);
                    assert_eq!(GetWindowThreadProcessId(target,None),owner);
                    let job=enqueue(&BOX,enter,h,owner,Instant::now()).unwrap();
                    PostMessageW(Some(target),WM_EXCLUSIVE,WPARAM(job.id),LPARAM(0)).unwrap();
                    assert_eq!(job.poll(&BOX,Instant::now()),None);
                    job
                }).join().unwrap();
                let mut msg=MSG::default();
                assert!(PeekMessageW(&mut msg,Some(hwnd),WM_EXCLUSIVE,WM_EXCLUSIVE,PM_REMOVE).as_bool());
                DispatchMessageW(&msg);
                assert_eq!(ticket.poll(&BOX,Instant::now()),Some(Outcome::Applied(enter)));
            }
            DestroyWindow(hwnd).unwrap();
            UnregisterClassW(name,Some(instance.into())).unwrap();
        }
    }
    #[test]
    fn exclusive_owner_does_not_wait_for_frame_thread(){
        let mail=Mutex::new(None);
        let t=Instant::now();
        let ticket=enqueue(&mail,true,7,9,t).unwrap();
        assert_eq!(ticket.poll(&mail,t),None);
        assert!(take(&mail,ticket.id,Some((7,8))).is_none());
        assert!(take(&mail,ticket.id,Some((8,9))).is_none());
        let job=take(&mail,ticket.id,Some((7,9))).unwrap();
        assert!(mail.try_lock().is_ok());
        assert_eq!(ticket.poll(&mail,t+Duration::from_secs(3)),None);
        job.reply.send(Outcome::Applied(true)).unwrap();
        assert_eq!(ticket.poll(&mail,t+Duration::from_secs(3)),Some(Outcome::Applied(true)));
    }
    #[test]
    fn exclusive_late_window_message_cannot_run_a_newer_request(){
        let mail=Mutex::new(None);
        let t=Instant::now();
        let old=enqueue(&mail,true,1,1,t).unwrap();
        assert_eq!(old.poll(&mail,t+DISPATCH_LIMIT),Some(Outcome::NotStarted));
        let next=enqueue(&mail,false,1,1,t+DISPATCH_LIMIT).unwrap();
        assert!(take(&mail,old.id,Some((1,1))).is_none());
        let job=take(&mail,next.id,Some((1,1))).unwrap();
        assert!(!job.task);
        job.reply.send(Outcome::Reverted).unwrap();
        assert_eq!(next.poll(&mail,t+DISPATCH_LIMIT),Some(Outcome::Reverted));
    }
}
