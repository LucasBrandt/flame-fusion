use std::alloc::*;
use std::ptr::NonNull;
#[derive(Clone, Copy)]
struct Say(u8);
unsafe impl Allocator for Say {
    fn allocate(&self, l: Layout) -> Result<NonNull<[u8]>, AllocError> { println!("get {} {}", l.size(), l.align()); Global.allocate(l) }
    unsafe fn deallocate(&self, p: NonNull<u8>, l: Layout) { println!("give {} {}", l.size(), l.align()); unsafe { Global.deallocate(p, l) } }
}
struct D(u8);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn take(b: Box<[D], Say>) -> usize { b.len() }
fn v1<T, A: Allocator>(t: T, a: A) -> Vec<T, A> { (Box::new_in([t], a) as Box<[T], A>).into_vec() }
fn main() {
    let b = Box::new_in([D(1), D(2)], Say(3)) as Box<[D], Say>;
    println!("{}", b.len());
    drop(b);
    let b: Box<[u16], Say> = Box::new_in([5, 6, 7], Say(3));
    let mut v = b.into_vec();
    v.push(8);
    println!("{v:?}");
    println!("{}", take(Box::new_in([D(3)], Say(1))));
    println!("{}", v1(9u64, Say(3))[0]);
}
