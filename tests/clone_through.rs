// clone() looks through what has no Clone of its own; Lazy cells drop what they made.
use std::sync::*; use std::cell::*; use std::rc::Rc; use std::ops::Deref; use std::mem::ManuallyDrop;
#[derive(Clone, Debug)] struct C { v: Vec<u8>, n: u8 } impl Drop for C { fn drop(&mut self) { println!("drop {}", self.n); } }
static L: LazyLock<C> = LazyLock::new(|| C { v: vec![1], n: 1 }); fn get() -> C { L.clone() }
struct Own(C); impl Deref for Own { type Target = C; fn deref(&self) -> &C { &self.0 } }
fn main() {
    let mut a = get(); a.v.push(2); a.n = 2; println!("{:?} {:?}", a, *L); drop(a); println!("{:?}", get().v);
    let m = Mutex::new(C { v: vec![3], n: 3 }); let mut b = m.lock().unwrap().clone(); b.v.push(4); b.n = 4; println!("{:?} {:?}", b, m.lock().unwrap().v);
    let r = RefCell::new(C { v: vec![5], n: 5 }); let mut c = r.borrow().clone(); c.v.push(6); c.n = 6; println!("{:?} {:?}", c, r.borrow().v); let mut c2 = r.borrow_mut().clone(); c2.v.push(6); c2.n = 60; println!("{:?} {:?}", c2, r.borrow().v);
    let lc = LazyCell::new(|| C { v: vec![7], n: 7 }); let mut d = lc.clone(); d.v.push(8); d.n = 8; println!("{:?} {:?}", d, lc.v); let rw = RwLock::new(vec![1]); let mut e = rw.read().unwrap().clone(); e.push(2); println!("{:?} {:?}", e, rw); let mut e = rw.write().unwrap().clone(); e.push(3); println!("{:?} {:?}", e, rw);
    let o = Own(C { v: vec![9], n: 9 }); let mut f = o.clone(); f.v.push(1); f.n = 10; println!("{:?} {:?}", f, o.v); let rc = Rc::new(C { v: vec![1], n: 11 }); let g = rc.clone(); println!("{}", Rc::ptr_eq(&rc, &g)); let md = ManuallyDrop::new(C { v: vec![1], n: 12 }); let mut h = md.clone(); h.n = 13; println!("{} {}", h.n, md.n);
    let s: LazyLock<String> = LazyLock::new(|| "x".to_string()); let mut t = s.clone(); t.push('y'); println!("{} {}", t, *s); let w: LazyLock<Rc<Cell<u8>>> = LazyLock::new(|| Rc::new(Cell::new(1))); let x = w.clone(); x.set(2); println!("{} {}", w.get(), Rc::strong_count(&x));
    let mu = Mutex::new(1); let q = &mu; let k = q.clone(); *k.lock().unwrap() = 5; println!("{:?}", mu.lock().unwrap()); let at = atomic::AtomicU8::new(1); let q = &at; q.clone().store(4, atomic::Ordering::SeqCst); println!("{:?}", at); let g = &m.lock().unwrap(); println!("{}", g.clone().n); let lr = &*L; println!("{}", lr.clone().n);
    println!("{} {}", s.to_string(), s.to_owned()); let z = OnceLock::from(vec![1]); let mut y = z.clone(); y.get_mut().unwrap().push(2); println!("{:?} {:?}", y, z);
}
