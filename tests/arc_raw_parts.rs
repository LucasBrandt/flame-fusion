use std::mem::{self, size_of, ManuallyDrop, MaybeUninit}; use std::ptr; use std::pin::Pin;
use std::sync::{Arc, Weak, atomic::{AtomicUsize, Ordering::SeqCst}}; use std::rc::Rc;
#[derive(Debug, Clone)] struct N { a: Arc<u32>, w: Weak<u32>, b: Box<u16>, r: Option<Rc<str>> }
static DROPS: AtomicUsize = AtomicUsize::new(0);
struct D(u8); impl Drop for D { fn drop(&mut self) { DROPS.fetch_add(self.0 as usize, SeqCst); } }
trait T { fn go(&self) -> u8; } impl T for D { fn go(&self) -> u8 { self.0 } }
fn swap<X>(a: &mut X, b: &mut X) { unsafe { let t = ptr::read(a); ptr::copy_nonoverlapping(b, a, 1); ptr::write(b, t); } }
unsafe fn erased(p: *const (), f: unsafe fn(*const ()) -> u8) -> u8 { f(p) }
unsafe fn call(p: *const ()) -> u8 { let d = ManuallyDrop::new(Arc::from_raw(p as *const D)); let e = (*d).clone(); e.go() + Arc::strong_count(&e) as u8 }
fn main() {
    println!("{} {} {} {}", size_of::<Arc<dyn T>>(), size_of::<Option<Weak<u8>>>(), size_of::<Option<Pin<Box<u8>>>>(), size_of::<N>());
    let a = Arc::new(7u32); let mut n = N { a: a.clone(), w: Arc::downgrade(&a), b: Box::new(3), r: Some("r".into()) };
    let mut m = N { a: Arc::new(9), w: Weak::new(), b: Box::new(4), r: None };
    swap(&mut n, &mut m); println!("{:?} {:?} {} {}", n, m.w.upgrade(), Arc::strong_count(&a), Arc::weak_count(&a));
    let p = Arc::into_raw(a); unsafe { Arc::increment_strong_count(p); println!("{} {}", *p, Arc::strong_count(&*ManuallyDrop::new(Arc::from_raw(p)))); Arc::decrement_strong_count(p); drop(Arc::from_raw(p)); }
    println!("{}", Arc::strong_count(&m.a));
    let d = Arc::new(D(5)); let raw = Arc::into_raw(d.clone()) as *const (); println!("{} {}", unsafe { erased(raw, call) }, ptr::eq(raw as *const D, Arc::as_ptr(&d)));
    unsafe { drop(Arc::from_raw(raw as *const D)); } let o: Arc<dyn T> = d; println!("{} {}", o.go(), DROPS.load(SeqCst)); drop(o); println!("{}", DROPS.load(SeqCst));
    let mut u: MaybeUninit<Box<D>> = MaybeUninit::uninit(); u.write(Box::new(D(2))); let b = unsafe { u.assume_init() }; let q = Box::into_raw(b); unsafe { (*q).0 = 10; drop(Box::from_raw(q)); } println!("{}", DROPS.load(SeqCst));
    let s: Arc<[D]> = vec![D(1), D(1)].into(); let t: Arc<[u8]> = Arc::from(*b"abc"); println!("{} {:?} {}", s.len(), t, mem::size_of_val(&*t)); drop(s); println!("{}", DROPS.load(SeqCst));
}
