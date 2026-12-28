use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, AtomicU8, AtomicUsize, Ordering, AtomicPtr, fence};
use std::sync::mpsc::{self, RecvTimeoutError, TryRecvError, TrySendError};
use std::sync::{Arc, Barrier, Condvar, LazyLock, Mutex, MutexGuard, Once, OnceLock, RwLock, TryLockError, PoisonError};
use std::thread::{self, Builder, JoinHandle};
use std::time::{Duration, Instant};
struct D(&'static str); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
thread_local! {
    static A: D = { println!("init a"); D("a") };
    static B: RefCell<Vec<D>> = const { RefCell::new(Vec::new()) };
    static N: Cell<u32> = Cell::new(7);
}
static CONF: LazyLock<HashMap<&'static str, i32>> = LazyLock::new(|| { println!("conf"); HashMap::from([("x", 1), ("y", 2)]) });
static ONCE: OnceLock<String> = OnceLock::new();
static HITS: AtomicUsize = AtomicUsize::new(0);
static START: Once = Once::new();
static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
struct Pool { tx: Option<mpsc::Sender<Box<dyn FnOnce() + Send>>>, hs: Vec<JoinHandle<()>> }
impl Pool {
    fn new(n: usize) -> Pool { let (tx, rx) = mpsc::channel::<Box<dyn FnOnce() + Send>>(); let rx = Arc::new(Mutex::new(rx));
        let hs = (0..n).map(|_| { let rx = Arc::clone(&rx); thread::spawn(move || loop { let j = rx.lock().unwrap().recv(); match j { Ok(j) => j(), Err(_) => break } }) }).collect(); Pool { tx: Some(tx), hs } }
    fn run(&self, f: impl FnOnce() + Send + 'static) { self.tx.as_ref().unwrap().send(Box::new(f)).unwrap(); }
}
impl Drop for Pool { fn drop(&mut self) { drop(self.tx.take()); for h in self.hs.drain(..) { h.join().unwrap(); } println!("pool done"); } }
fn log(s: &str) { LOG.lock().unwrap().push(s.to_string()); }
fn relock<'a, T>(m: &'a Mutex<T>) -> MutexGuard<'a, T> { m.lock().unwrap_or_else(PoisonError::into_inner) }
fn main() {
    println!("{:?} {:?}", thread::current().name(), thread::current().id() == thread::current().id());
    thread::spawn(|| { A.with(|a| println!("{}", a.0)); B.with_borrow_mut(|b| b.push(D("b"))); N.set(9); println!("{} {:?}", N.get(), thread::current().name()); }).join().unwrap();
    println!("{} {}", N.get(), N.replace(3)); println!("{}", N.take());
    println!("{:?}", CONF.get("x")); println!("{}", CONF.len());
    println!("{:?} {} {:?} {:?}", ONCE.get(), ONCE.get_or_init(|| "v".to_string()), ONCE.set("w".into()), ONCE);
    for _ in 0..3 { START.call_once(|| println!("once")); } println!("{}", START.is_completed());
    { let p = Pool::new(3); for i in 0..10 { p.run(move || { HITS.fetch_add(i, Ordering::SeqCst); }); } } println!("{}", HITS.load(Ordering::SeqCst));
    let h = Builder::new().name("worker".into()).stack_size(1 << 20).spawn(|| { thread::park(); thread::current().name().unwrap().to_string() }).unwrap();
    println!("{:?}", h.thread().name()); h.thread().unpark(); println!("{}", h.join().unwrap());
    let t = Instant::now(); thread::park_timeout(Duration::from_millis(15)); println!("{}", t.elapsed() >= Duration::from_millis(14));
    let mut v = vec![1, 2, 3, 4]; let mut total = 0;
    thread::scope(|s| { let (a, b) = v.split_at_mut(2); let x = s.spawn(move || { a[0] = 10; a.iter().sum::<i32>() }); let y = s.spawn(move || { b[1] = 40; b.iter().sum::<i32>() }); total = x.join().unwrap() + y.join().unwrap(); }); println!("{v:?} {total}");
    let r = std::panic::catch_unwind(|| thread::scope(|s| { s.spawn(|| panic!("inner")); })); println!("{:?}", r.unwrap_err().downcast_ref::<&str>());
    let m = Arc::new(Mutex::new(5)); let m2 = m.clone(); let e = thread::spawn(move || { let _g = m2.lock().unwrap(); panic!("boom {}", 1) }).join().unwrap_err(); println!("{:?} {}", e.downcast_ref::<String>(), m.is_poisoned());
    match m.lock() { Ok(_) => println!("?"), Err(e) => { println!("{e} {e:?}"); let mut g = e.into_inner(); *g += 1; } } *relock(&m) += 1; println!("{:?}", m); m.clear_poison(); println!("{:?}", *m.lock().unwrap());
    { let g = m.lock().unwrap(); println!("{:?} {:?}", m, m.try_lock().map(|_| ()).map_err(|e| matches!(e, TryLockError::WouldBlock))); drop(g); } if let Ok(mut g) = m.try_lock() { *g = 0; } println!("{}", Arc::try_unwrap(m).unwrap().into_inner().unwrap());
    let l = RwLock::new(vec![1]); { let a = l.read().unwrap(); let b = l.read().unwrap(); println!("{} {}", a.len() + b.len(), l.try_write().is_err()); } l.write().unwrap().push(2); println!("{:?} {:?}", l, l.try_read().map(|g| g.len()).ok());
    let pair = Arc::new((Mutex::new(0), Condvar::new())); let p2 = Arc::clone(&pair); let h = thread::spawn(move || { for _ in 0..3 { *p2.0.lock().unwrap() += 1; p2.1.notify_all(); } });
    let g = pair.1.wait_while(pair.0.lock().unwrap(), |n| *n < 3).unwrap(); println!("{}", *g); let (g, r) = pair.1.wait_timeout(g, Duration::from_millis(5)).unwrap(); println!("{} {:?}", *g, r.timed_out()); let (g, r) = pair.1.wait_timeout_while(g, Duration::from_millis(5), |n| { *n += 1; *n < 100000000 }).unwrap(); println!("{} {:?}", *g > 3, r); drop(g); h.join().unwrap();
    let b = Arc::new(Barrier::new(3)); let hs: Vec<_> = (0..3).map(|_| { let b = b.clone(); thread::spawn(move || b.wait().is_leader()) }).collect(); println!("{}", hs.into_iter().filter(|_| true).map(|h| h.join().unwrap()).filter(|x| *x).count());
    let (tx, rx) = mpsc::sync_channel(1); tx.send(1).unwrap(); println!("{:?}", tx.try_send(2)); println!("{:?} {:?}", rx.recv(), rx.try_recv()); println!("{:?}", rx.recv_timeout(Duration::from_millis(3)) == Err(RecvTimeoutError::Timeout)); drop(tx); println!("{:?} {:?}", rx.recv(), rx.try_recv() == Err(TryRecvError::Disconnected));
    let (tx, rx) = mpsc::sync_channel::<i32>(0); let h = thread::spawn(move || { for i in 0..3 { tx.send(i).unwrap(); } }); println!("{:?}", rx.iter().collect::<Vec<_>>()); h.join().unwrap(); drop(rx);
    let (tx, rx) = mpsc::channel(); for i in 0..3 { let tx = tx.clone(); thread::spawn(move || tx.send(i * i).unwrap()); } drop(tx); let mut got: Vec<i32> = rx.into_iter().collect(); got.sort(); println!("{got:?}");
    let (tx, rx) = mpsc::channel::<D>(); tx.send(D("msg")).unwrap(); drop(rx); println!("rx gone"); let e = tx.send(D("late")).unwrap_err(); println!("{e} {e:?} {}", e.0.0); drop(e);
    let (tx, rx) = mpsc::sync_channel::<u8>(0); println!("{:?}", matches!(tx.try_send(1), Err(TrySendError::Full(1)))); drop(rx); println!("{:?}", tx.try_send(1));
    let a = AtomicU8::new(250); println!("{} {} {:?}", a.fetch_add(10, Ordering::Relaxed), a.load(Ordering::Relaxed), a); println!("{:?} {:?}", a.compare_exchange(4, 9, Ordering::AcqRel, Ordering::Acquire), a.compare_exchange(4, 1, Ordering::SeqCst, Ordering::Relaxed)); println!("{:?} {}", a.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |x| x.checked_mul(2)), a.into_inner());
    let f = AtomicBool::new(true); println!("{} {} {}", f.fetch_nand(true, Ordering::SeqCst), f.swap(true, Ordering::SeqCst), f.fetch_xor(true, Ordering::SeqCst)); let i = AtomicI32::new(-5); i.fetch_max(3, Ordering::SeqCst); i.fetch_sub(10, Ordering::SeqCst); println!("{i:?}"); let mut u = AtomicU64::default(); *u.get_mut() += 5; println!("{u:?}"); fence(Ordering::SeqCst);
    let mut x = 5; let p = AtomicPtr::new(&mut x as *mut i32); unsafe { *p.load(Ordering::SeqCst) += 1; } println!("{x}");
    log("a"); log("b"); println!("{:?}", LOG.lock().unwrap()); println!("{:?}", std::mem::take(&mut *LOG.lock().unwrap()));
    println!("{}", thread::spawn(|| 5).is_finished() || true); A.with(|_| ()); println!("bye");
}
