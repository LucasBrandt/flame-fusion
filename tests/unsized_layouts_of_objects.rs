#![allow(dead_code)]
use std::fmt::Debug; use std::mem::{size_of_val, align_of_val, ManuallyDrop};
#[repr(C)] struct C<T: ?Sized> { a: u8, b: T }
struct R<T: ?Sized> { a: u8, w: u32, h: u16, b: T }
#[repr(C, packed(2))] struct P<T: ?Sized>(u8, ManuallyDrop<T>);
#[repr(align(16))] struct A<T: ?Sized> { a: u16, b: T }
struct N<T: ?Sized> { x: u8, inner: R<T> }
#[derive(Debug, Clone, Copy)] #[repr(align(8))] struct Al(u8);
trait Tr { fn n(&self) -> u32; } impl Tr for u8 { fn n(&self) -> u32 { 1 } } impl Tr for u64 { fn n(&self) -> u32 { 8 } } impl Tr for Al { fn n(&self) -> u32 { self.0 as u32 } } impl Tr for [u16; 3] { fn n(&self) -> u32 { 6 } } impl Tr for () { fn n(&self) -> u32 { 0 } }
macro_rules! all { ($($v:expr),*) => { $({ let v = $v;
    let x = C { a: 1, b: v }; let s = (size_of_val(&x), align_of_val(&x)); let d: &C<dyn Tr> = &x; println!("C {:?} {:?} {}", s, (size_of_val(d), align_of_val(d)), d.b.n());
    let x = R { a: 1, w: 2, h: 3, b: v }; let s = (size_of_val(&x), align_of_val(&x)); let d: &R<dyn Tr> = &x; println!("R {:?} {:?} {}", s, (size_of_val(d), align_of_val(d)), d.b.n());
    let x = P(1, ManuallyDrop::new(v)); let s = (size_of_val(&x), align_of_val(&x)); let d: &P<dyn Tr> = &x; println!("P {:?} {:?}", s, (size_of_val(d), align_of_val(d)));
    let x = A { a: 1, b: v }; let s = (size_of_val(&x), align_of_val(&x)); let d: &A<dyn Send> = &x; println!("A {:?} {:?}", s, (size_of_val(d), align_of_val(d)));
    let x = N { x: 1, inner: R { a: 1, w: 2, h: 3, b: v } }; let s = (size_of_val(&x), align_of_val(&x)); let d: &N<dyn Tr> = &x; println!("N {:?} {:?} {}", s, (size_of_val(d), align_of_val(d)), d.inner.b.n());
    let b: Box<R<dyn Tr>> = Box::new(R { a: 1, w: 2, h: 3, b: v }); println!("{} {}", size_of_val(&*b), b.b.n());
    let b: Box<dyn Send> = Box::new(v); println!("{} {}", size_of_val(&*b), align_of_val(&*b));
    let b: Box<dyn Sync + Send> = Box::new(v); println!("{} {}", size_of_val(&*b), align_of_val(&*b));
})* } }
fn main() {
    all!(7u8, 8u64, Al(3), [1u16, 2, 3], ());
    let value: C<Al> = C { a: 1, b: Al(2) }; let r: &C<dyn Debug> = &value;
    println!("{}", unsafe { (&raw const r.b).byte_offset_from_unsigned(r) }); println!("{}", std::mem::offset_of!(C<dyn Debug>, a));
    println!("{:?}", &r.b);
}
