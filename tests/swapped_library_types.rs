// All kinds of things of std, swapped and replaced through a `&mut`.
use std::collections::*;
use std::sync::{mpsc, Arc, Mutex, RwLock, Condvar, Barrier, Once, OnceLock, atomic::*};
use std::thread;
use std::time::{Duration, Instant, SystemTime};
use std::cell::*;
fn sw<T>(a: &mut T, b: &mut T) { std::mem::swap(a, b) }
fn rp<T>(a: &mut T, b: T) -> T { std::mem::replace(a, b) }
struct Of<T>(T);
macro_rules! both { ($what:expr, $a:expr, $b:expr, $see:expr) => {{
    let (mut a, mut b) = ($a, $b); let see = $see; sw(&mut a, &mut b); let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let c = rp(&mut a, b); see(&a); see(&c); let mut o = Of(a); let d = rp(&mut o.0, c); see(&o.0); see(&d); let mut v = vec![o.0, d]; v.swap(0, 1); see(&v[0]); if let [x, y] = &mut v[..] { sw(x, y); } see(&v[0]); see(&v[1]); }));
    println!("{} {}", $what, r.is_ok());
}} }
fn main() {
    let rx = |n: i32| { let (t, r) = mpsc::channel(); for i in 0..9 { t.send(n + i).unwrap(); } r };
    both!("receiver", rx(10), rx(20), |r: &mpsc::Receiver<i32>| print!("{:?} ", r.recv()));
    let (t, r) = mpsc::channel(); let (u, s) = mpsc::channel();
    both!("sender", t, u, |r: &mpsc::Sender<i32>| r.send(1).unwrap()); println!("{} {}", r.iter().count(), s.iter().count());
    let (t, r) = mpsc::sync_channel(9); let (u, s) = mpsc::sync_channel(9);
    both!("sync sender", t, u, |r: &mpsc::SyncSender<i32>| r.send(1).unwrap()); println!("{} {}", r.iter().count(), s.iter().count());
    both!("handle", thread::spawn(|| 1), thread::spawn(|| 2), |_: &thread::JoinHandle<i32>| ());
    let (mut a, mut b) = (thread::spawn(|| 1), thread::spawn(|| 2)); sw(&mut a, &mut b); println!("{} {}", a.join().unwrap(), b.join().unwrap());
    both!("mutex", Mutex::new(1), Mutex::new(2), |m: &Mutex<i32>| print!("{} ", m.lock().unwrap()));
    both!("rwlock", RwLock::new(1), RwLock::new(2), |m: &RwLock<i32>| print!("{} ", m.read().unwrap()));
    both!("condvar", Condvar::new(), Condvar::new(), |m: &Condvar| m.notify_all());
    both!("barrier", Barrier::new(1), Barrier::new(1), |m: &Barrier| print!("{} ", m.wait().is_leader()));
    both!("once", Once::new(), { let o = Once::new(); o.call_once(|| ()); o }, |m: &Once| print!("{} ", m.is_completed()));
    both!("oncelock", OnceLock::from(1), OnceLock::new(), |m: &OnceLock<i32>| print!("{:?} ", m.get()));
    both!("oncecell", OnceCell::from(1), OnceCell::new(), |m: &OnceCell<i32>| print!("{:?} ", m.get()));
    both!("atomic", AtomicI32::new(1), AtomicI32::new(2), |m: &AtomicI32| print!("{:?} ", m.load(Ordering::SeqCst)));
    both!("cell", Cell::new(1), Cell::new(2), |m: &Cell<i32>| print!("{:?} ", m.get()));
    both!("refcell", RefCell::new(1), RefCell::new(2), |m: &RefCell<i32>| print!("{:?} ", m.borrow()));
    both!("arc", Arc::new(1), Arc::new(2), |m: &Arc<i32>| print!("{:?} ", m));
    both!("weak", Arc::downgrade(&Arc::new(1)), std::sync::Weak::new(), |m: &std::sync::Weak<i32>| print!("{:?} ", m.upgrade()));
    both!("duration", Duration::from_secs(1), Duration::from_secs(2), |m: &Duration| print!("{:?} ", m));
    let i = Instant::now(); both!("instant", i, i + Duration::from_secs(1), |m: &Instant| print!("{:?} ", *m - i));
    let i = SystemTime::now(); both!("system", i, i + Duration::from_secs(1), |m: &SystemTime| print!("{:?} ", m.duration_since(i).unwrap()));
    both!("heap", BinaryHeap::from([1, 3]), BinaryHeap::from([2]), |m: &BinaryHeap<i32>| print!("{:?} ", m.peek()));
    both!("deque", VecDeque::from([1, 3]), VecDeque::from([2]), |m: &VecDeque<i32>| print!("{:?} ", m));
    both!("list", LinkedList::from([1, 3]), LinkedList::from([2]), |m: &LinkedList<i32>| print!("{:?} ", m));
    both!("map", BTreeMap::from([(1, 3)]), BTreeMap::from([(2, 4)]), |m: &BTreeMap<i32, i32>| print!("{:?} ", m));
    both!("set", BTreeSet::from([1, 3]), BTreeSet::from([2, 4]), |m: &BTreeSet<i32>| print!("{:?} ", m));
    both!("hash", HashMap::from([(1, 3)]), HashMap::from([(2, 4)]), |m: &HashMap<i32, i32>| print!("{:?} ", m));
    both!("hashset", HashSet::from([1]), HashSet::from([2]), |m: &HashSet<i32>| print!("{:?} ", m));
    both!("string", "a".to_string(), "b".to_string(), |m: &String| print!("{:?} ", m));
    both!("path", std::path::PathBuf::from("a"), std::path::PathBuf::from("b"), |m: &std::path::PathBuf| print!("{:?} ", m));
    both!("osstring", std::ffi::OsString::from("a"), std::ffi::OsString::from("b"), |m: &std::ffi::OsString| print!("{:?} ", m));
    both!("cstring", std::ffi::CString::new("a").unwrap(), std::ffi::CString::new("b").unwrap(), |m: &std::ffi::CString| print!("{:?} ", m));
    both!("chars", "abcdefgh".chars(), "ijklmnop".chars(), |m: &std::str::Chars| print!("{:?} ", m.as_str()));
    both!("range", 0..3, 4..9, |m: &std::ops::Range<i32>| print!("{:?} ", m));
    both!("fn", i32::abs as fn(i32) -> i32, i32::signum as fn(i32) -> i32, |m: &fn(i32) -> i32| print!("{:?} ", m(-3)));
    both!("boxfn", Box::new(|x| x + 1) as Box<dyn Fn(i32) -> i32>, Box::new(|x| x + 2) as Box<dyn Fn(i32) -> i32>, |m: &Box<dyn Fn(i32) -> i32>| print!("{:?} ", m(-3)));
    both!("arr", [1, 2], [3, 4], |m: &[i32; 2]| print!("{:?} ", m));
    both!("tuple", (1, 'a'), (2, 'b'), |m: &(i32, char)| print!("{:?} ", m));
    both!("cursor", std::io::Cursor::new(vec![1u8]), std::io::Cursor::new(vec![2u8, 3]), |m: &std::io::Cursor<Vec<u8>>| print!("{:?} ", m));
    both!("ip", std::net::Ipv4Addr::new(1, 2, 3, 4), std::net::Ipv4Addr::LOCALHOST, |m: &std::net::Ipv4Addr| print!("{:?} ", m));
    both!("thread id", thread::current().id(), thread::spawn(|| thread::current().id()).join().unwrap(), |m: &thread::ThreadId| print!("{} ", *m == thread::current().id()));
    both!("thread", thread::current(), thread::current(), |m: &thread::Thread| print!("{:?} ", m.name()));
    both!("command", std::process::Command::new("a"), std::process::Command::new("b"), |m: &std::process::Command| print!("{:?} ", m));
    both!("builder", thread::Builder::new(), thread::Builder::new(), |_: &thread::Builder| ());
}
