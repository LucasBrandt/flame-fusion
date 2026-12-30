// refused: `retain` of a Vec with an allocator of the program's is not supported
use std::alloc::*; use std::ptr::NonNull;
struct Say; unsafe impl Allocator for Say { fn allocate(&self, l: Layout) -> Result<NonNull<[u8]>, AllocError> { println!("allocate {}", l.size()); Global.allocate(l) } unsafe fn deallocate(&self, p: NonNull<u8>, l: Layout) { println!("free {}", l.size()); unsafe { Global.deallocate(p, l) } } }
fn main() {
    let mut v = Vec::with_capacity_in(3, Say); v.push(1u8); v.push(2); v.push(9);
    v.retain(|x| *x > 1); println!("{:?}", v);
}
