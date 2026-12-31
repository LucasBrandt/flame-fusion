// A pointer to a lock is to the lock itself, whatever is in it.
use std::sync::Mutex;
use std::sync::atomic::*;
mod m { #[derive(Debug)] pub struct Mutex<T>(pub T); #[derive(Debug)] pub struct RefMut<T>(pub T); }
fn main() {
    let a = Mutex::new(m::Mutex(5));
    let p: *const Mutex<m::Mutex<i32>> = &a;
    let g = a.lock().unwrap();
    let q: *const m::Mutex<i32> = &*g;
    println!("{:?}", unsafe { &(*q).0 });
    drop(g);
    println!("{:?}", unsafe { &*p });
    let b = Mutex::new(AtomicUsize::new(5));
    let p: *const Mutex<AtomicUsize> = &b;
    println!("{:?}", unsafe { &*p }.lock().unwrap().load(Ordering::SeqCst));
    let n = 6;
    let pn: *const i32 = &n;
    let b = Mutex::new(&n);
    let p: *const Mutex<&i32> = &b;
    println!("{:?} {}", unsafe { &*p }.lock().unwrap(), unsafe { *pn });
    let b = Mutex::new(&a);
    let p: *const Mutex<&Mutex<m::Mutex<i32>>> = &b;
    println!("{:?}", unsafe { &*p }.lock().unwrap().lock().unwrap());
    let b = Mutex::new(Box::new(Mutex::new(9)));
    let p: *const Mutex<Box<Mutex<i32>>> = &b;
    println!("{:?}", unsafe { &*p }.lock().unwrap().lock().unwrap());
    let c = std::cell::RefCell::new(m::RefMut(1));
    let mut g = c.borrow_mut();
    let p: *mut m::RefMut<i32> = &mut *g;
    unsafe { (*p).0 += 1 };
    let p: *mut std::cell::RefMut<m::RefMut<i32>> = &mut g;
    unsafe { (**p).0 += 1 };
    println!("{:?}", g);
}
