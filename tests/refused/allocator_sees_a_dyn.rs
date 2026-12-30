// refused: a global allocator that does more than hand everything on to another one would have to see every allocation of std's, and Ruby makes them its own way: a Box would have to ask it
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
struct Counting; static COUNT: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { COUNT.fetch_add(1, Ordering::Relaxed); System.alloc(l) }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { System.dealloc(p, l) }
}
#[global_allocator] static A: Counting = Counting;
fn n() -> usize { COUNT.load(Ordering::Relaxed) }
struct H { b: Box<dyn Fn() -> i32> } fn main() { let k = 1; let h = H { b: Box::new(move || k) }; drop(h); println!("{}", n()); }