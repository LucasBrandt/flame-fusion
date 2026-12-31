// The same by raw pointers, Pin and Rc::get_mut.
use std::fmt::Debug; use std::pin::Pin; use std::rc::Rc; use std::cell::RefCell; use std::mem::*;
trait Shape { fn area(&self) -> i64; fn grow(&mut self); }
impl Shape for bool { fn area(&self) -> i64 { *self as i64 } fn grow(&mut self) { *self = !*self } }
impl Shape for u16 { fn area(&self) -> i64 { *self as i64 } fn grow(&mut self) { *self += 1 } }
#[derive(Debug, Clone)] struct H<T: ?Sized>(u8, T);
struct G<T: ?Sized> { n: i32, x: RefCell<T> }
trait Dummy {}
fn poke(h: &mut H<dyn Shape>) { h.1.grow(); println!("{} {} {}", h.0, size_of_val(h), align_of_val(h)) }
fn main() {
    let mut b = H(1, false); poke(&mut b); println!("{:?}", b); if !b.1 { println!("no") }
    let p: *mut H<dyn Shape> = &mut b; unsafe { (*p).1.grow(); println!("{}", (*p).1.area()); (*p).0 = 7; } println!("{:?} {}", b, if b.1 { 1 } else { 2 });
    let mut d = H(2, true); { let r0: Pin<&mut H<bool>> = Pin::new(&mut d); let r: Pin<&mut H<dyn Shape>> = r0; println!("{}", r.1.area()); } println!("{}", if d.1 { 1 } else { 2 });
    let mut x = Box::new(H(3, false)); { let r: &mut H<dyn Shape> = &mut *x; r.1.grow(); } println!("{}", if x.1 { 1 } else { 2 }); let mut y: Box<H<dyn Shape>> = x; y.1.grow(); println!("{}", y.1.area()); poke(&mut y);
    let mut a = Rc::new(H(4, false)); { let r: &mut H<dyn Shape> = Rc::get_mut(&mut a).unwrap(); r.1.grow(); } let z: Rc<H<dyn Shape>> = a.clone(); println!("{} {}", z.1.area(), if a.1 { "yes" } else { "no" });
    let mut e = H(1, false); let mut f = e.clone(); poke(&mut e); poke(&mut f); swap(&mut e.1, &mut f.1); replace(&mut e.1, false); println!("{:?} {:?} {}", e, f, e.1 || f.1); let e2 = e.clone(); poke(&mut e); println!("{}", if e2.1 { "t" } else { "f" });
    let mut m = H(1, ManuallyDrop::new(false)); println!("{}", *m.1);
}
