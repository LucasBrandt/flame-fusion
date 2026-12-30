// refused: a global allocator that does more than hand everything on to another one would have to see every allocation of std's, and Ruby makes them its own way: nobody has looked whether `collect` of Iter asks it
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
struct Counting; static COUNT: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { COUNT.fetch_add(1, Ordering::Relaxed); System.alloc(l) }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { System.dealloc(p, l) }
}
#[global_allocator] static A: Counting = Counting;
fn n() -> usize { COUNT.load(Ordering::Relaxed) }
fn main() { println!("{:?} {}", (0..3).map(|x| x + 1).collect::<Vec<i32>>().len(), n()); }
