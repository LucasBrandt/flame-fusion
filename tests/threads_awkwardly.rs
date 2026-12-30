use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, TryRecvError, TrySendError};
use std::sync::{Arc, Barrier, Condvar, Mutex, MutexGuard, Once, OnceLock, RwLock, TryLockError, Weak};
use std::thread::{self, Builder, JoinHandle};
use std::time::{Duration, Instant};

struct Say(&'static str, Arc<Mutex<Vec<String>>>);
impl Drop for Say { fn drop(&mut self) { self.1.lock().unwrap_or_else(|e| e.into_inner()).push(format!("-{} {}", self.0, thread::panicking())); } }
const MS: fn(u64) -> Duration = Duration::from_millis;

fn main() {
    std::panic::set_hook(Box::new(|i| { let t = thread::current(); println!("[{:?} {}]", t.name(), i.payload_as_str().unwrap_or("?")); }));
    let log = Arc::new(Mutex::new(Vec::new()));
    // What a thread leaves behind.
    let l = log.clone();
    let h = Builder::new().name("worker".into()).stack_size(1 << 20).spawn(move || { let _a = Say("a", l.clone()); let b = Say("b", l); if true { panic!("x{}", 1) } drop(b); 5 }).unwrap();
    println!("{:?} {:?}", h.thread().name(), h.thread().id() != thread::current().id());
    let e = h.join().unwrap_err(); println!("{:?} {:?}", e.downcast_ref::<String>(), e.is::<&str>());
    println!("{:?}", log.lock().unwrap().drain(..).collect::<Vec<_>>());
    println!("{:?}", thread::spawn(|| std::panic::panic_any(7u8)).join().map_err(|e| *e.downcast::<u8>().unwrap()));
    println!("{:?}", thread::spawn(|| std::panic::resume_unwind(Box::new("quiet"))).join().map_err(|e| *e.downcast::<&str>().unwrap()));
    println!("{:?}", std::panic::catch_unwind(|| Builder::new().name("a\0b".into()).spawn(|| ())).is_err());
    // Locals, and their ends.
    thread_local! { static T: RefCell<Option<Say>> = const { RefCell::new(None) }; static N: Cell<u32> = const { Cell::new(3) }; }
    let l = log.clone();
    thread::spawn(move || { T.with(|t| *t.borrow_mut() = Some(Say("local", l.clone()))); N.set(N.get() + 1); l.lock().unwrap().push(format!("n {}", N.get())); }).join().unwrap();
    println!("{} {:?}", N.get(), log.lock().unwrap().drain(..).collect::<Vec<_>>());
    // Scopes.
    let mut v = vec![1, 2, 3]; let mut sum = 0;
    let r = thread::scope(|s| { let h = s.spawn(|| { v.push(4); v.len() }); let sum = &mut sum; let k = s.spawn(move || { *sum += 5; s.spawn(|| 9).join().unwrap() }); (h.join().unwrap(), k.join().unwrap()) });
    println!("{r:?} {v:?} {sum}");
    let r = std::panic::catch_unwind(|| thread::scope(|s| { s.spawn(|| panic!("inside")); thread::sleep(MS(5)); 1 })); println!("{:?}", r.map_err(|e| e.downcast_ref::<&str>().map(|s| s.to_string())));
    let r = thread::scope(|s| s.spawn(|| -> i32 { panic!("seen") }).join().is_err()); println!("{r}");
    // Poison.
    let m = Arc::new(Mutex::new(1)); let m2 = m.clone();
    let _ = thread::spawn(move || { let mut g = m2.lock().unwrap(); *g = 2; panic!("held") }).join();
    println!("{} {:?} {:?}", m.is_poisoned(), m.lock().map(|g| *g).map_err(|e| *e.into_inner()), m);
    println!("{:?}", match m.try_lock() { Err(TryLockError::Poisoned(e)) => **e.get_ref(), _ => 0 }); m.clear_poison(); println!("{:?} {:?}", m.lock(), m.try_lock().map(|g| *g).is_ok());
    let g: MutexGuard<i32> = m.lock().unwrap(); println!("{:?} {:?}", m, thread::scope(|s| s.spawn(|| matches!(m.try_lock(), Err(TryLockError::WouldBlock))).join().unwrap())); drop(g);
    let rw = RwLock::new(5); { let a = rw.read().unwrap(); let b = rw.try_read().unwrap(); println!("{} {} {}", *a + *b, rw.try_write().is_err(), rw.is_poisoned()); }
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let _r = rw.read().unwrap(); panic!("reader") })); println!("{}", rw.is_poisoned());
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let _r = rw.write().unwrap(); panic!("writer") })); println!("{} {:?}", rw.is_poisoned(), rw);
    // Channels.
    let (tx, rx) = mpsc::sync_channel::<i32>(1); println!("{:?} {:?} {:?}", rx.try_recv(), tx.try_send(1), tx.try_send(2));
    let t = thread::spawn(move || { let r = (tx.send(3), tx.send(4)); drop(tx); r }); println!("{:?} {:?}", rx.recv(), rx.recv_timeout(Duration::from_secs(5)));
    drop(rx); println!("{:?}", t.join().unwrap().0.map_err(|e| e.to_string()));
    let (tx, rx) = mpsc::channel::<Say>(); println!("{:?} {:?}", rx.recv_timeout(MS(3)).map(|_| ()).err() == Some(RecvTimeoutError::Timeout), rx.try_recv().err() == Some(TryRecvError::Empty));
    tx.send(Say("one", log.clone())).unwrap(); tx.send(Say("two", log.clone())).unwrap(); drop(rx.recv()); drop(rx); println!("{:?}", log.lock().unwrap().drain(..).collect::<Vec<_>>());
    let e = tx.send(Say("late", log.clone())).unwrap_err(); println!("{} {e:?} {:?}", e, e.0.0); drop(e);
    let (tx, rx) = mpsc::channel(); for i in 0..3 { let tx = tx.clone(); thread::spawn(move || { thread::sleep(MS(i * 8)); tx.send(i).unwrap() }); } drop(tx); println!("{:?}", rx.iter().collect::<Vec<_>>()); println!("{:?}", rx.try_iter().count());
    let (tx, rx) = mpsc::sync_channel::<u8>(0); println!("{:?}", matches!(tx.try_send(1), Err(TrySendError::Full(1)))); let h = thread::spawn(move || rx.recv()); tx.send(9).unwrap(); println!("{:?}", h.join().unwrap());
    // Waiting.
    let p = Arc::new((Mutex::new(0), Condvar::new())); let q = p.clone();
    let h = thread::spawn(move || { let g = q.1.wait_while(q.0.lock().unwrap(), |n| *n < 3).unwrap(); *g }); for _ in 0..3 { *p.0.lock().unwrap() += 1; p.1.notify_all(); } println!("{}", h.join().unwrap());
    let (g, t) = p.1.wait_timeout(p.0.lock().unwrap(), MS(4)).unwrap(); println!("{} {}", *g, t.timed_out()); drop(g);
    let (g, t) = p.1.wait_timeout_while(p.0.lock().unwrap(), MS(4), |n| *n > 5).unwrap(); println!("{} {}", *g, t.timed_out()); drop(g);
    let b = Arc::new(Barrier::new(3)); let hs: Vec<JoinHandle<bool>> = (0..3).map(|_| { let b = b.clone(); thread::spawn(move || b.wait().is_leader()) }).collect(); println!("{}", hs.into_iter().filter(|_| true).map(|h| h.join().unwrap()).filter(|x| *x).count());
    let o = Once::new(); let c = AtomicUsize::new(0); thread::scope(|s| for _ in 0..4 { s.spawn(|| o.call_once(|| { c.fetch_add(1, Ordering::SeqCst); })); }); println!("{:?} {}", c, o.is_completed());
    let o = Once::new(); let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| o.call_once(|| panic!("once")))); println!("{:?}", std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| o.call_once(|| ()))).is_err()); o.call_once_force(|s| println!("{}", s.is_poisoned())); println!("{}", o.is_completed());
    let l: OnceLock<String> = OnceLock::new(); println!("{:?} {:?} {:?} {:?}", l.get(), l.set("a".into()), l.set("b".into()), l.get_or_init(|| "c".into())); println!("{l:?}");
    thread::current().unpark(); let t = Instant::now(); thread::park(); println!("{}", t.elapsed() < Duration::from_secs(1)); let t = Instant::now(); thread::park_timeout(MS(5)); println!("{}", t.elapsed() >= MS(4));
    let f = Arc::new(AtomicBool::new(false)); let f2 = f.clone(); let h = thread::spawn(move || { while !f2.load(Ordering::Acquire) { thread::park(); } "awake" }); f.store(true, Ordering::Release); h.thread().unpark(); println!("{:?} {}", h.join(), Arc::strong_count(&f));
    let w: Weak<AtomicBool> = Arc::downgrade(&f); drop(f); println!("{:?}", w.upgrade().is_none());
    let h = thread::spawn(|| 1); while !h.is_finished() { thread::yield_now(); } println!("{:?} {:?}", h.join(), thread::current().name());
}
