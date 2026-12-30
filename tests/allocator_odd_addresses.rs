// A global allocator that gives out odd addresses for bytes, and one place after another for all else.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Odd;

unsafe impl GlobalAlloc for Odd {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if l.align() > 1 {
            return ROOM.take(l);
        }
        let p = System.alloc(Layout::from_size_align_unchecked(l.size() + 1, 2));
        if p.is_null() { p } else { p.add(1) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        if l.align() == 1 {
            System.dealloc(p.sub(1), Layout::from_size_align_unchecked(l.size() + 1, 2));
        }
    }
}

struct Room { bytes: UnsafeCell<[u64; 1024]>, used: AtomicUsize }
unsafe impl Sync for Room {}
static ROOM: Room = Room { bytes: UnsafeCell::new([0; 1024]), used: AtomicUsize::new(0) };

impl Room {
    unsafe fn take(&self, l: Layout) -> *mut u8 {
        let at = self.used.fetch_add(l.size().div_ceil(8), Relaxed);
        if at + l.size().div_ceil(8) > 1024 || l.align() > 8 { std::ptr::null_mut() } else { (self.bytes.get() as *mut u64).add(at) as *mut u8 }
    }
}

#[global_allocator]
static ODD: Odd = Odd;

fn main() {
    let v = vec![33u8; 100];
    let mut w = v.clone();
    w.push(1);
    let b: Box<[u8]> = w.clone().into();
    println!("{} {} {} {}", v.as_ptr() as usize % 2, w.as_ptr() as usize % 2, b.as_ptr() as usize % 2, Box::into_raw(Box::new(true)) as usize % 2);
    let before = ROOM.used.load(Relaxed);
    let x = Box::into_raw(Box::new(5u64));
    let y = Box::into_raw(Box::new(7u64));
    let z = vec![1u32, 2, 3];
    println!("{} {}", y as usize - x as usize, z.as_ptr() as usize - y as usize);
    let (x, y) = unsafe { (Box::from_raw(x), Box::from_raw(y)) };
    println!("{} {:?} {:?} {}", x, y, z, ROOM.used.load(Relaxed) - before);
}
