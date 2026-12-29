//# portable-atomic = { version = "1", features = ["float"] }
use portable_atomic::{AtomicF64, AtomicU128, AtomicUsize, Ordering::*};
fn main() {
    let a = AtomicU128::new(u128::MAX - 1);
    println!("{} {}", a.fetch_add(1, SeqCst), a.load(SeqCst));
    println!("{:?}", a.compare_exchange(u128::MAX, 5, AcqRel, Acquire));
    let f = AtomicF64::new(1.5);
    f.fetch_add(2.0, Relaxed);
    println!("{:?} {}", f, f.fetch_max(9.0, Relaxed));
    println!("{} {}", AtomicUsize::new(6).fetch_and(3, SeqCst), AtomicU128::is_lock_free());
}
