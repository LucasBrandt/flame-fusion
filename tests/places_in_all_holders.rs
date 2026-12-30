// The place of a reference in an Rc, a guard, a Box, a Pin or a wrapper of the program's own is that place.
use std::rc::Rc; use std::sync::{Arc, Mutex, RwLock}; use std::cell::{RefCell, Ref}; use std::ops::{Deref, DerefMut}; use std::borrow::Cow; use std::mem::ManuallyDrop; use std::pin::Pin;
trait W { fn w(&self) -> String; fn m(&mut self) { } }
impl W for i64 { fn w(&self) -> String { "w1".to_string() } fn m(&mut self) { *self += 1; } }
impl<T: W + ?Sized> W for &mut T { fn w(&self) -> String { format!("w4({}) {}", (&**self).w(), self as *const Self as usize % 8) } fn m(&mut self) { (**self).m() } }
impl<T: W> W for &T { fn w(&self) -> String { format!("w9({}) {}", (&**self).w(), self as *const Self as usize % 8) } }
struct My<T>(T);
impl<T> Deref for My<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
impl<T> DerefMut for My<T> { fn deref_mut(&mut self) -> &mut T { &mut self.0 } }
fn all<T: W + Unpin>(what: &str, mk: &mut dyn FnMut() -> T) {
    print!("{what}: "); 
    { let r = Rc::new(mk()); print!("{} {} ", r.w(), (*r).w()); let q = &r; print!("{} ", q.w()); }
    { let r = Arc::new(mk()); print!("{} {} ", r.w(), (*r).w()); }
    println!();
    { let r = RefCell::new(mk()); print!("{} {} ", r.borrow().w(), (*r.borrow()).w()); r.borrow_mut().m(); let mut g = r.borrow_mut(); g.m(); print!("{} ", g.w()); }
    { let r = Mutex::new(mk()); print!("{} ", r.lock().unwrap().w()); let mut g = r.lock().unwrap(); (*g).m(); print!("{} ", g.w()); }
    { let r = RwLock::new(mk()); print!("{} ", r.read().unwrap().w()); }
    println!();
    { let mut r = My(mk()); r.m(); print!("{} {} {} ", r.w(), (*r).w(), r.0.w()); let q = &r; print!("{} ", q.w()); }
    { let mut r = Box::new(mk()); r.m(); print!("{} {} ", r.w(), (*r).w()); let q = &r; print!("{} ", q.w()); }
    println!();
    { let mut r = ManuallyDrop::new(mk()); r.m(); print!("{} {} ", r.w(), (*r).w()); }
    { let mut r = Pin::new(Box::new(mk())); r.m(); print!("{} {} ", r.w(), (*r).w()); }
    { let mut x = mk(); let mut r = Pin::new(&mut x); r.m(); print!("{} {} ", r.w(), (*r).w()); }
    { let mut r = std::panic::AssertUnwindSafe(mk()); r.m(); print!("{} ", r.w()); }
    println!();
    { let mut r = vec![mk()]; r[0].m(); print!("{} {} ", r[0].w(), r.first().unwrap().w()); for x in &r { print!("{} ", x.w()); } for x in &mut r { x.m(); print!("{} ", x.w()); } }
    { let mut r = Some(mk()); r.as_mut().unwrap().m(); print!("{} ", r.as_ref().unwrap().w()); if let Some(x) = &r { print!("{} ", x.w()); } }
    { let r = Rc::new(RefCell::new(mk())); r.borrow_mut().m(); let q = Ref::map(r.borrow(), |x| x); print!("{} ", q.w()); }
    { let r = Rc::new(My(mk())); print!("{} {} ", r.w(), (**r).w()); let r = My(Rc::new(mk())); print!("{} ", r.w()); let r = Box::new(Rc::new(mk())); print!("{} ", r.w()); let r = Rc::new(Box::new(mk())); print!("{} ", r.w()); }
    println!();
}
fn main() {
    let c: Cow<i64> = Cow::Owned(4); println!("{}", c.w());
    let mut a = 5i64; let p = &mut a as *mut i64;
    all("i64", &mut || 1i64);
    all("&i64", &mut || &7i64);
    all("&&i64", &mut || &&7i64);
    all("&mut i64", &mut || unsafe { &mut *p });
    all("&mut &mut i64", &mut || Box::leak(Box::new(unsafe { &mut *p })));
    all("&&mut i64", &mut || &*Box::leak(Box::new(unsafe { &mut *p })));
    println!("{a}");
}
