use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
struct Counting;
static COUNT: AtomicUsize = AtomicUsize::new(0);
static BYTES: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        COUNT.fetch_add(1, Ordering::Relaxed);
        BYTES.fetch_add(l.size(), Ordering::Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        BYTES.fetch_sub(l.size(), Ordering::Relaxed);
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Counting = Counting;
fn n() -> (usize, usize) {
    (COUNT.load(Ordering::Relaxed), BYTES.load(Ordering::Relaxed))
}
fn main() {
    let a = n();
    let b: Box<[i32]> = Box::new([1, 2, 3]);
    let c = n();
    println!("{} {}", c.0 - a.0, c.1 - a.1);
    let v = b.into_vec();
    let d = n();
    println!("{} {}", d.0 - a.0, v.len());
    let b: Box<[i32]> = v.into();
    let d = n();
    println!("{} {}", d.0 - a.0, b[2]);
    drop(b);
    let d = n();
    let e: Box<[u8]> = Box::new([]);
    let d = n();
    println!("{} {}", d.0 - a.0, e.len());
}
