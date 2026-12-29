//# parking_lot_core = "0.10"
use parking_lot_core::{park, unpark_one, DEFAULT_PARK_TOKEN, DEFAULT_UNPARK_TOKEN};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
fn main() {
    let flag = Arc::new(AtomicBool::new(false));
    let f = flag.clone();
    let t = std::thread::spawn(move || {
        let key = &*f as *const _ as usize;
        while !f.load(Ordering::Acquire) {
            unsafe { park(key, || !f.load(Ordering::Acquire), || {}, |_, _| {}, DEFAULT_PARK_TOKEN, None) };
        }
        println!("woken");
    });
    flag.store(true, Ordering::Release);
    unsafe { unpark_one(&*flag as *const _ as usize, |_| DEFAULT_UNPARK_TOKEN) };
    t.join().unwrap();
}
