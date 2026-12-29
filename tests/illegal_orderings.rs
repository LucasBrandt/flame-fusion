use std::sync::atomic::*; use std::sync::atomic::Ordering::*; use std::panic::catch_unwind as c;
fn main() {
    static A: AtomicU8 = AtomicU8::new(0); static P: AtomicPtr<u8> = AtomicPtr::new(std::ptr::null_mut()); static B: AtomicBool = AtomicBool::new(false);
    for o in [Relaxed, Acquire, Release, AcqRel, SeqCst] {
        let _ = c(|| println!("{o:?} load {}", A.load(o)));
        let _ = c(|| { B.load(o); P.load(o); });
        let _ = c(|| { A.store(1, o); println!("{o:?} store"); });
        let _ = c(|| { B.store(true, o) }); let _ = c(|| P.store(std::ptr::null_mut(), o));
        let _ = c(|| println!("{o:?} cx {:?}", A.compare_exchange(1, 2, SeqCst, o)));
        let _ = c(|| { let _ = B.compare_exchange_weak(false, true, SeqCst, o); }); let _ = c(|| { let _ = A.fetch_update(SeqCst, o, |x| Some(x)); });
        let _ = c(|| { fence(o); println!("{o:?} fence") }); let _ = c(|| compiler_fence(o));
    }
}
