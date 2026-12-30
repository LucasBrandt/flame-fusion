use std::alloc::{AllocError, Allocator, Global, Layout};
use std::cell::Cell;
use std::ptr::NonNull;
struct T(Cell<i32>);
unsafe impl Allocator for T {
    fn allocate(&self, l: Layout) -> Result<NonNull<[u8]>, AllocError> {
        self.0.set(self.0.get() + 1);
        println!("+ {} {}", l.size(), l.align());
        Global.allocate(l)
    }
    unsafe fn deallocate(&self, p: NonNull<u8>, l: Layout) {
        self.0.set(self.0.get() - 1);
        println!("- {} {}", l.size(), l.align());
        unsafe { Global.deallocate(p, l) }
    }
}
#[derive(Debug, Clone, PartialEq)]
struct D(u8);
impl Drop for D {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}
fn main() {
    let a = T(Cell::new(0));
    {
        let b1: Box<[u8; 0], &T> = Box::new_in([], &a);
        let b2: Box<[u8], &T> = b1.clone();
        let b3 = b2.clone();
        println!("{:?} {}", b3, b3 == b2);
    }
    {
        let mut v: Vec<u8, &T> = Vec::with_capacity_in(100, &a);
        v.shrink_to_fit();
        println!("{}", v.capacity());
    }
    {
        let v: Vec<(), &T> = Vec::with_capacity_in(100, &a);
        let _b: Box<[()], &T> = v.into_boxed_slice();
        let b2: Box<[()], &T> = Box::new_in([(), (), ()], &a);
        let v2: Vec<(), &T> = b2.into();
        println!("{} {}", v2.len(), v2.capacity());
    }
    {
        let b: Box<[D], &T> = Box::new_in([D(1), D(2)], &a);
        let mut v: Vec<D, &T> = b.into();
        println!("{} {}", v.len(), v.capacity());
        v.push(D(3));
        let b: Box<[D], &T> = v.into();
        println!("{b:?}");
        let v = b.into_vec();
        println!("{} {}", v.len(), v.capacity());
    }
    {
        let b: Box<[i32; 3], &T> = Box::new_in([1, 2, 3], &a);
        let c: Box<[i32], &T> = b;
        println!("{} {:?}", c.len(), c.iter().rev().collect::<Vec<_>>());
    }
    println!("{}", a.0.get());
}
