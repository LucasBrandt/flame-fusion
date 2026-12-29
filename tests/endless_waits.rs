use std::sync::*; use std::cell::LazyCell; use std::time::Duration; use std::sync::mpsc::*;
fn f<T: std::str::FromStr>(t: &str) -> Option<T> { std::str::FromStr::from_str(t).ok() }

fn main() { 
 println!("{:?} {:?}", f::<u8>("256"), f::<i32>("5")); let x: i64 = std::str::FromStr::from_str("7").unwrap(); println!("{x}");
 let (tx, rx) = channel::<()>(); let j = std::thread::spawn(move || rx.recv_timeout(Duration::from_secs(u64::MAX))); std::thread::sleep(Duration::from_millis(20)); println!("{:?}", tx.send(())); println!("{:?}", j.join().unwrap());
 std::thread::spawn(|| std::thread::sleep(Duration::MAX)); let p = Arc::new((Mutex::new(0), Condvar::new())); let q = p.clone(); let k = std::thread::spawn(move || { let g = q.0.lock().unwrap(); let (g, t) = q.1.wait_timeout_while(g, Duration::MAX, |x| *x == 0).unwrap(); println!("{} {}", *g, t.timed_out()); }); std::thread::sleep(Duration::from_millis(20)); *p.0.lock().unwrap() = 1; p.1.notify_all(); k.join().unwrap();
 let o = Once::new(); let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| o.call_once(|| panic!("x")))); let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| o.wait())); }
