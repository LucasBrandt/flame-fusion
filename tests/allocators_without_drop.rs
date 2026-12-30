// Box and Vec give their memory back also if the program has no `Drop` of its own.
use std::alloc::*; use std::ptr::NonNull;
struct Say; unsafe impl Allocator for Say { fn allocate(&self, l: Layout) -> Result<NonNull<[u8]>, AllocError> { println!("allocate {}", l.size()); Global.allocate(l) } unsafe fn deallocate(&self, p: NonNull<u8>, l: Layout) { println!("free {}", l.size()); unsafe { Global.deallocate(p, l) } } }
fn len(v: Vec<u8, Say>) -> usize { v.len() }
struct Two { a: Box<u32, Say>, b: Vec<u16, Say> }
fn main() {
    { let b = Box::new_in(5u64, Say); println!("{b}"); }
    { let mut v = Vec::with_capacity_in(3, Say); v.push(1u8); println!("{}", len(v)); }
    { let mut v = Vec::new_in(Say); v.extend([1u16, 2]); let t = Two { a: Box::new_in(9, Say), b: v }; println!("{} {:?}", t.a, t.b); }
    { let mut v = Vec::new_in(Say); v.push(7i32); for x in v { println!("{x}"); } }
    let mut o = Some(Box::new_in(1u8, Say)); o = None; println!("{}", o.is_none());
}
