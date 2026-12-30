// exit: 101
// A global allocator hears of what a panic needs: its text as it grows, the locks, what it carries. A destructor that runs then sees all that.
#![allow(warnings)]
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
extern "C" { fn write(fd: i32, p: *const u8, n: usize) -> isize; }
fn say(what: &[u8], a: usize, b: usize) {
    let mut t = [b' '; 60]; let mut n = 0;
    for c in what { t[n] = *c; n += 1; }
    for x in [a, b] { let mut d = 10000; while d > 0 { t[n] = b'0' + (x / d % 10) as u8; n += 1; d /= 10; } n += 1; }
    t[n] = b'\n';
    unsafe { write(2, t.as_ptr(), n + 1); }
}
struct S;
unsafe impl GlobalAlloc for S {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { say(b"  alloc ", l.size(), l.align()); System.alloc(l) }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { say(b"  free  ", l.size(), l.align()); System.dealloc(p, l) }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 { say(b"  realloc ", l.size(), n); System.realloc(p, l, n) }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 { say(b"  zeroed ", l.size(), l.align()); System.alloc_zeroed(l) }
}
#[global_allocator] static A: S = S;
struct T(u8); impl Drop for T { fn drop(&mut self) { say(b"drop ", self.0 as usize, 0) } }

struct Shown(i32);
impl std::fmt::Display for Shown {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        say(b"shows ", self.0 as usize, 0);
        write!(f, "<{}|{:>5}>", self.0, "ab")
    }
}

fn main() {
    let _last = T(1);
    let list = vec![1u8, 2, 3];
    println!("{}", list.len());
    let _first = T(2);
    if list.len() == 3 {
        panic!("{} is one of {:?}, and {} is not, nor is {:#?}", Shown(5), list, 1_000, Some(0.5));
    }
}
