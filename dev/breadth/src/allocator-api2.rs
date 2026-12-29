//# allocator-api2 = "0.4"
use allocator_api2::{alloc::{AllocError, Allocator, Global, Layout}, boxed::Box, vec, vec::Vec};
use std::cell::Cell;
use std::ptr::NonNull;
struct Counting<'a>(&'a Cell<i32>);
unsafe impl Allocator for Counting<'_> {
    fn allocate(&self, l: Layout) -> Result<NonNull<[u8]>, AllocError> { self.0.set(self.0.get() + 1); Global.allocate(l) }
    unsafe fn deallocate(&self, p: NonNull<u8>, l: Layout) { self.0.set(self.0.get() - 1); unsafe { Global.deallocate(p, l) } }
}
fn main() {
    let n = Cell::new(0);
    let mut v = Vec::new_in(Counting(&n));
    v.extend([1, 2, 3]);
    println!("{v:?} {}", n.get());
    let b = Box::new_in("x", Counting(&n));
    println!("{b} {}", n.get());
    drop((v, b));
    println!("{} {:?}", n.get(), vec![5; 2]);
}
