use std::sync::{Arc, Mutex, RwLock, PoisonError, MutexGuard, TryLockError};
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let m = Arc::new(Mutex::new(0)); let c = m.clone(); let _ = std::thread::spawn(move || { let _l = c.lock().unwrap(); panic!(); }).join();
    let x = m.lock().unwrap_or_else(|mut e| { **e.get_mut() = 1; m.clear_poison(); e.into_inner() }); println!("{} {}", *x, m.is_poisoned()); drop(x);
    let w = Arc::new(RwLock::new(vec![0])); let c = w.clone(); let _ = std::thread::spawn(move || { let _l = c.write().unwrap(); panic!(); }).join();
    let x = w.write().unwrap_or_else(|mut e| { e.get_mut().push(3); **e.get_mut() = vec![5]; e.get_mut().push(6); println!("{:?} {}", **e.get_ref(), e); w.clear_poison(); e.into_inner() }); println!("{:?}", *x); drop(x);
    let mut e = PoisonError::new(5); *e.get_mut() += 1; println!("{}", e.into_inner()); let (o, p) = (Mutex::new(1), Mutex::new(9)); let mut e = PoisonError::new(o.lock().unwrap()); { let g: &mut MutexGuard<i32> = e.get_mut(); **g += 4; } println!("{}", **e.get_ref()); *e.get_mut() = p.lock().unwrap(); println!("{}", e.into_inner()); println!("{}", o.try_lock().is_ok()); println!("{}", matches!(o.try_lock(), Ok(_) | Err(TryLockError::WouldBlock)));
}
