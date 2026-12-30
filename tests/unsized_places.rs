use std::mem::{size_of_val, ManuallyDrop}; use std::rc::Rc; use std::ptr::addr_of; use std::alloc::Layout; use std::any::Any;
struct S<T: ?Sized> { a: u8, b: T } trait Tr { fn n(&self) -> u32; } impl Tr for u32 { fn n(&self) -> u32 { *self } } impl Tr for D { fn n(&self) -> u32 { self.0 as u32 } }
struct D(u8); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
impl<T: ?Sized + Tr> S<T> { fn both(&self) -> u32 { self.a as u32 + self.b.n() } }
#[repr(C, packed(2))] struct P<T: ?Sized>(u8, ManuallyDrop<T>);
fn low(x: &S<dyn Tr>) -> u32 { x.both() }
fn main() {
    let s = S { a: 1, b: 5u32 }; let r: &S<dyn Tr> = &s;
    println!("{} {}", unsafe { (&raw const r.b).byte_offset_from(r) }, unsafe { (&raw const r.a).byte_offset_from(r) });
    println!("{} {}", std::ptr::addr_eq(r, &s), std::ptr::addr_eq(&raw const r.b, &raw const s.b)); println!("{} {} {}", low(&s), s.b + 1, size_of_val(&r.b));
    { let d = S { a: 2, b: D(9) }; println!("{}", low(&d)); println!("{} {}", low(&d), d.b.0); }
    let b: Box<S<dyn Tr>> = Box::new(S { a: 2, b: D(8) }); println!("{} {}", b.both(), size_of_val(&*b)); drop(b);
    let p = P(0, ManuallyDrop::new(1usize)); let q: &P<dyn Send> = &p;
    println!("{} {}", unsafe { addr_of!(p.1).cast::<u8>().offset_from(addr_of!(p.0)) }, unsafe { addr_of!(q.1).cast::<u8>().offset_from(addr_of!(q.0)) });
    let x: Box<dyn Any + Send> = Box::new(D(3)); let l = Layout::for_value(&*x); let y: Box<dyn Send> = x; println!("{}", l == Layout::for_value(&*y)); println!("before"); drop(y);
    let rc: Rc<S<dyn Tr>> = Rc::new(S { a: 1, b: 6u32 }); println!("{} {}", rc.both(), size_of_val(&*rc));
    let m = std::cell::RefCell::new(4u64); let m: &std::cell::RefCell<dyn Send> = &m; println!("{}", m.try_borrow().is_ok());
    let z: Box<dyn Send> = Box::new("abc"); println!("{}", size_of_val(&*z)); let z: Box<dyn Send> = Box::new(vec![1u8]); println!("{}", size_of_val(&*z)); let z: &dyn Sync = &"x"; println!("{}", size_of_val(z));
}
