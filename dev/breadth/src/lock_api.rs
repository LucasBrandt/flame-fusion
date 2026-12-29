//# lock_api = "0.5"
use lock_api::RawMutex;
use std::sync::atomic::{AtomicBool, Ordering};
pub struct RawSpinlock(AtomicBool);
unsafe impl RawMutex for RawSpinlock {
    const INIT: RawSpinlock = RawSpinlock(AtomicBool::new(false));
    type Guard = ();
    fn lock(&self) {
        while self.try_lock().is_none() {}
    }
    fn try_lock(&self) -> Option<()> {
        self.0.compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).ok().map(|_| ())
    }
    unsafe fn unlock(&self, _: ()) {
        self.0.store(false, Ordering::Release);
    }
    fn is_locked(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}
pub type Spinlock<T> = lock_api::Mutex<RawSpinlock, T>;
fn main() {
    let m = Spinlock::new(vec![1]);
    {
        let mut g = m.lock();
        g.push(2);
        println!("{:?} {}", *g, m.try_lock().is_none());
    }
    println!("{:?}", m);
    println!("{:?}", m.into_inner());
}
