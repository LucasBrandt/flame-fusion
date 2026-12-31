use std::cell::{Cell, RefCell, UnsafeCell};
use std::mem::offset_of;
use std::sync::atomic::AtomicU16;
struct S { n: u32, c: Cell<u32>, i: In }
struct In { r: RefCell<u64>, u: UnsafeCell<(u8, u8)>, a: AtomicU16 }
impl S {
    fn at(&self) -> *mut u32 { self.c.as_ptr() }
    fn u(&self) -> *mut (u8, u8) { self.i.u.get() }
    fn a(&self) -> *mut u16 { let i = &self.i; i.a.as_ptr() }
}
fn s(n: u32) -> S { S { n, c: Cell::new(n), i: In { r: RefCell::new(1), u: UnsafeCell::new((1, 2)), a: AtomicU16::new(1) } } }
fn main() {
    let v = vec![s(1), s(2)];
    let b = v.as_ptr() as usize;
    let size = size_of::<S>();
    println!("{}", v[1].at() as usize - b == size + offset_of!(S, c));
    println!("{}", v[1].u() as usize - b == size + offset_of!(S, i) + offset_of!(In, u));
    println!("{}", v[1].a() as usize - b == size + offset_of!(S, i) + offset_of!(In, a));
    for (k, x) in v.iter().enumerate() {
        println!("{} {}", x.at() as usize - b == k * size + offset_of!(S, c), x.c.as_ptr() as usize - x as *const S as usize == offset_of!(S, c));
    }
    let bx = Box::new(s(4));
    println!("{}", bx.at() as usize - &*bx as *const S as usize == offset_of!(S, c));
    println!("{}", (&raw const bx.c).cast::<u32>() == bx.c.as_ptr().cast_const());


    println!("{}", bx.n);
}
