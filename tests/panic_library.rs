// Where the rest of std says it panicked: time, io, formatting, threads, thread locals, wrappers.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::*; use std::collections::*; use std::sync::*; use std::cell::*; use std::io::{self, *}; use std::fmt; use std::future::Future;
fn t<T>(n: &str, f: impl FnOnce() -> T) { eprintln!("{n}"); let _ = catch_unwind(AssertUnwindSafe(f)); }
#[inline(never)] fn id<T>(x: T) -> T { x }
struct Dm; impl fmt::Debug for Dm { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.debug_map().value(&1).finish() } }
struct Dm2; impl fmt::Debug for Dm2 { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.debug_map().key(&1).finish() } }
struct Dm3; impl fmt::Debug for Dm3 { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.debug_map().key(&1).key(&2).finish() } }
struct Bad; impl fmt::Display for Bad { fn fmt(&self, _: &mut fmt::Formatter) -> fmt::Result { Err(fmt::Error) } }
struct Nop; impl std::task::Wake for Nop { fn wake(self: Arc<Self>) {} }
struct ShortR; impl Read for ShortR { fn read(&mut self, b: &mut [u8]) -> io::Result<usize> { Ok(b.len() + 5) } }
struct Ends; impl Drop for Ends { fn drop(&mut self) { let r = catch_unwind(|| LATE.with(|x| *x.borrow())); eprintln!("late {}", r.is_err()); } }
thread_local! { static LATE: RefCell<i32> = RefCell::new(1); static E1: RefCell<Option<Ends>> = RefCell::new(None); }
fn main() {
    t("env set", || unsafe { std::env::set_var("a=b", "c") });
    t("env set2", || unsafe { std::env::set_var("", "c") });
    t("env rm", || unsafe { std::env::remove_var("") });
    t("ready", || { let mut cx = std::task::Context::from_waker(std::task::Waker::noop()); let mut r = std::pin::pin!(std::future::ready(1)); let _ = r.as_mut().poll(&mut cx); let _ = r.as_mut().poll(&mut cx); });
    t("take", || { let mut b = [0u8; 3]; ShortR.take(3).read(&mut b).unwrap(); });
    t("read_exact", || { let mut b = [0u8; 3]; (&b"ab"[..]).read_exact(&mut b).unwrap(); });
    t("bufread", || { let mut s = String::new(); BufReader::new(ShortR).read_line(&mut s).unwrap(); });
    t("ioslice", || { let mut s = IoSlice::new(&[1, 2]); s.advance(3); });
    t("ioslices", || { let mut a = [IoSlice::new(&[1, 2])]; IoSlice::advance_slices(&mut &mut a[..], 3); });
    t("instant sub", || id(Instant::now()) - Duration::MAX);
    t("instant +=", || { let mut i = id(Instant::now()); i += Duration::MAX; i });
    t("systime", || id(SystemTime::now()) + Duration::MAX);
    t("systime sub", || id(SystemTime::UNIX_EPOCH) - Duration::MAX);
    t("durs", || [Duration::MAX, Duration::MAX].iter().sum::<Duration>());
    t("durs2", || vec![Duration::MAX, Duration::MAX].into_iter().sum::<Duration>());
    t("u32*dur", || 3 * id(Duration::MAX));
    t("from f32", || Duration::from_secs_f32(id(-1.0)));
    t("f big", || Duration::from_secs_f64(id(1e30)));
    t("div f", || Duration::from_secs(1).div_f64(id(0.0)));
    t("dur mins", || Duration::from_mins(id(u64::MAX)));
    t("dbgmap", || format!("{:?}", Dm)); t("dbgmap2", || format!("{:?}", Dm2)); t("dbgmap3", || format!("{:?}", Dm3));
    t("write", || { let mut s = String::new(); fmt::Write::write_fmt(&mut s, format_args!("{}", Bad)).unwrap(); });
    t("print", || println!("{}", Bad)); t("eprint", || eprintln!("{}", Bad));
    t("linked", || id(LinkedList::from([1, 2])).split_off(5));
    t("heap", || { let mut h = id(BinaryHeap::<i32>::new()); h.pop().unwrap(); });
    t("utf8", || String::from_utf8(vec![0xff]).unwrap()); t("utf8b", || std::str::from_utf8(&[65, 0xff]).unwrap().len());
    t("tls", || { E1.with(|e| *e.borrow_mut() = Some(Ends)); E1.with_borrow_mut(|_| E1.with_borrow(|_| ())) });
    t("tls set", || { E1.with_borrow(|_| E1.set(None)) });
    t("tls thread", || std::thread::spawn(|| { E1.with(|e| *e.borrow_mut() = Some(Ends)); LATE.with(|_| ()); }).join().is_ok());
    t("cell mutborrow", || { let c = RefCell::new(vec![1]); let g = c.borrow(); let r = c.try_borrow_mut(); assert!(r.is_ok(), "busy {}", g.len()); });
    t("condvar", || { let m = Mutex::new(false); let c = Condvar::new(); let g = m.lock().unwrap(); let (_g, r) = c.wait_timeout(g, Duration::from_millis(1)).unwrap(); assert!(!r.timed_out()); });
    t("sort order", || { let mut v: Vec<i32> = (0..200).collect(); let mut n = 0; v.sort_by(|_, _| { n += 7; if n % 3 == 0 { std::cmp::Ordering::Less } else { std::cmp::Ordering::Greater } }); });
    t("array from slice", || { let a: &[i32; 3] = id(&[1, 2][..]).try_into().unwrap(); a[0] });
    t("char", || char::from_u32(id(0xD800)).unwrap()); t("char try", || u8::try_from('é').map(|x| x + 1).unwrap() - char::from(200u8).to_string().len() as u8 * 200);
    t("parse f", || "x".parse::<f64>().unwrap()); t("parse b", || "x".parse::<bool>().unwrap()); t("parse c", || "xy".parse::<char>().unwrap());
    t("chunk by", || id(vec![1, 2, 3]).chunk_by(|a, b| a / (b - 2) == 1).count());
    t("bsearch", || id(vec![1, 2, 3]).binary_search_by(|a| (1 / (a - 2)).cmp(&0)));
    t("retain", || { let mut m = HashMap::from([(1, 0)]); m.retain(|k, v| k / *v > 0); });
    t("entry", || { let mut m: BTreeMap<i32, i32> = BTreeMap::new(); m.entry(1).and_modify(|v| *v += 1).or_insert_with(|| None.unwrap()); });
    t("scope", || std::thread::scope(|s| { let h = s.spawn(|| -> i32 { panic!("s1") }); h.join().unwrap() }));
    t("oncelock", || { static O: OnceLock<i32> = OnceLock::new(); O.set(1).unwrap(); O.set(2).unwrap(); });
    t("rc", || { let r = std::rc::Rc::new(5); let q = r.clone(); let n = std::rc::Rc::try_unwrap(r).unwrap(); n + *q });
    t("exit", || std::process::Command::new("/nonexistent").status().unwrap());
    t("file", || std::fs::read_to_string("/nonexistent").unwrap());
    t("cstr", || std::ffi::CString::new("a\0b").unwrap());
    t("ptr", || { let v = [1, 2]; let s = id(&v[..]); s.iter().rev().nth(2).expect("nth") + 1 });
    t("zst", || id(vec![(); 3])[3]);
    t("range idx", || { let r = id(2..=1); id("abc")[r].len() });
    t("ends", || id(vec![1, 2, 3])[..=5].len());
    t("array_windows", || id([1u8, 2, 3]).iter().copied().reduce(|a, b| a * 100 + b));
    t("i128", || id(i128::MAX) + 1); t("usize neg", || id(3usize) - id(4)); t("i8 cast", || id(100i8) * 2);
    t("wrapping type", || (std::num::Wrapping(id(1i32)) / std::num::Wrapping(id(0))).0);
    t("saturating", || (std::num::Saturating(id(1i32)) / std::num::Saturating(id(0))).0);
}
