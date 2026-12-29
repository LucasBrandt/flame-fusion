// A poisoned lock is let go of by the unwrap() that panics.
use std::sync::*; use std::panic::*;
fn main() {
    let m = Mutex::new(42);
    for i in 0..3 { let r = catch_unwind(AssertUnwindSafe(|| { let _g = m.lock().unwrap(); panic!("test {}", i); })); println!("{}", r.is_err()); }
    let r = catch_unwind(AssertUnwindSafe(|| { let _g = m.lock().unwrap(); panic!("test"); })); println!("{:?}", r.unwrap_err().downcast_ref::<String>());
    println!("{:?}", m.try_lock().is_err()); println!("{}", *m.lock().unwrap_or_else(|e| e.into_inner()));
    let r = RwLock::new(1); let _ = catch_unwind(AssertUnwindSafe(|| { let _g = r.write().unwrap(); panic!(); })); println!("{:?}", r.read().is_err()); println!("{:?}", catch_unwind(AssertUnwindSafe(|| { r.write().unwrap(); })).is_err()); println!("{:?}", r.try_write().is_err()); println!("{:?}", r.is_poisoned());
}
