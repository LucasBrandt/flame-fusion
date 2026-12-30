// A reference to something that leads to a number or an enum becomes one to that: which is where that is.
use std::ops::*; use std::rc::Rc; use std::sync::Arc; use std::cell::{RefCell, Ref}; use std::mem::ManuallyDrop; use std::pin::Pin;
#[derive(Debug, Clone, Copy, PartialEq)] enum E { A, B(u8) }
struct My<T>(T); impl<T> Deref for My<T> { type Target = T; fn deref(&self) -> &T { &self.0 } } impl<T> DerefMut for My<T> { fn deref_mut(&mut self) -> &mut T { &mut self.0 } }
fn at<T>(x: &T) -> usize { x as *const T as usize }
fn u(x: &u32) -> (u32, usize) { (*x, at(x)) } fn e(x: &E) -> (E, usize) { (*x, at(x)) } fn um(x: &mut u32) -> usize { *x += 1; at(x) }
fn a(x: &My<u32>) -> &u32 { x } fn b(x: &Rc<u32>) -> &u32 { x } fn c(x: &Box<u32>) -> &u32 { x } fn d<'a>(x: &'a Ref<'_, u32>) -> &'a u32 { x } fn f(x: &Arc<My<u32>>) -> &u32 { x } fn g(x: &ManuallyDrop<u32>) -> &u32 { x } fn h(x: &My<Rc<E>>) -> &E { x } fn j(x: &Pin<Box<u32>>) -> &u32 { x } fn k<'a>(x: &'a My<&'a u32>) -> &'a u32 { x } fn l<'a>(x: &'a &'a mut u32) -> &'a u32 { x }
fn main() {
    let mut m = My(2u32); println!("{} {} {}", u(&m) == (2, at(&m.0)), at(a(&m)) == at(&m.0), um(&mut m) == at(&m.0)); println!("{}", m.0);
    let r = Rc::new(3u32); println!("{} {} {}", u(&r) == (3, at(&*r)), at(b(&r)) == at(&*r), Rc::as_ptr(&r) as usize == at(&*r));
    let x = Box::new(4u32); println!("{} {}", u(&x) == (4, at(&*x)), at(c(&x)) == at(&*x));
    let y = RefCell::new(5u32); { let z = y.borrow(); println!("{} {} {}", u(&z) == (5, at(&*z)), at(d(&z)) == at(&*z), y.as_ptr() as usize == at(&*z)); }
    let w = Arc::new(My(6u32)); println!("{} {}", u(&w) == (6, at(&w.0)), at(f(&w)) == at(&w.0));
    let v = ManuallyDrop::new(7u32); println!("{} {}", u(&v) == (7, at(&*v)), at(g(&v)) == at(&*v));
    let t = My(Rc::new(E::B(1))); println!("{} {}", e(&t) == (E::B(1), at(&**t)), at(h(&t)) == at(&*t.0));
    let p = Box::pin(8u32); println!("{} {}", u(&p) == (8, at(&*p)), at(j(&p)) == at(&*p));
    let q = 9; let o = My(&q); println!("{} {}", u(&o) == (9, at(&q)), at(k(&o)) == at(&q)); let mut n = 1; let nn = at(&n); let s = &mut n; println!("{} {}", u(&s) == (1, nn), at(l(&s)) == nn);
}
