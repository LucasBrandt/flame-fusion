//# spin = "0.12"
use spin::{Barrier, Lazy, Mutex, Once, RwLock};
use std::sync::Arc;
static START: Once<u32> = Once::new();
static L: Lazy<String> = Lazy::new(|| "lazy".to_uppercase());
fn main() {
    let counter = Arc::new(Mutex::new(0));
    let hs: Vec<_> = (0..4).map(|_| { let c = counter.clone(); std::thread::spawn(move || for _ in 0..50 { *c.lock() += 1 }) }).collect();
    for h in hs { h.join().unwrap() }
    println!("{} {:?}", *counter.lock(), counter);
    println!("{} {} {:?}", START.call_once(|| 5), START.call_once(|| 6), START.get());
    let rw = RwLock::new(1);
    { let r = rw.read(); println!("{} {}", *r, rw.try_write().is_none()); }
    *rw.write() += 1;
    println!("{} {} {}", *rw.read(), *L, Barrier::new(1).wait().is_leader());
}
