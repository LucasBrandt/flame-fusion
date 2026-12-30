// Box and Vec with an allocator of the program's, and a global one that only passes on.

mod part_bj {
use std::alloc::*; use std::ptr::NonNull; use std::cell::Cell;
struct Count(Cell<i32>);
unsafe impl Allocator for Count {
    fn allocate(&self, l: Layout) -> Result<NonNull<[u8]>, AllocError> { self.0.set(self.0.get() + 1); println!("allocate {l:?}"); Global.allocate(l) }
    unsafe fn deallocate(&self, p: NonNull<u8>, l: Layout) { self.0.set(self.0.get() - 1); println!("deallocate {l:?}"); unsafe { Global.deallocate(p, l) } }
}
struct D(&'static str, bool); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); if self.1 { panic!("no") } } }
pub fn main() {
    let c = Count(Cell::new(0));
    { let mut b = Box::new_in(5u32, &c); *b += 1; println!("{b} {:?} {}", b, c.0.get()); let d = b.clone(); println!("{}", d == b); }
    println!("{}", c.0.get());
    { let b = Box::new_in(D("a", false), &c); println!("{}", b.0); }
    let b = Box::new_in(D("p", false), &c); let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| drop(b))); println!("{} {}", r.is_err(), c.0.get());
    let b = Box::new_in((), &c); println!("{} {}", c.0.get(), *(Box::new_in(7u8, &c)));
}
}

mod part_vj {
use std::alloc::*; use std::ptr::NonNull; use std::cell::Cell;
struct Count(Cell<i32>);
unsafe impl Allocator for Count {
    fn allocate(&self, l: Layout) -> Result<NonNull<[u8]>, AllocError> { self.0.set(self.0.get() + 1); println!("allocate {l:?}"); Global.allocate(l) }
    unsafe fn deallocate(&self, p: NonNull<u8>, l: Layout) { self.0.set(self.0.get() - 1); println!("deallocate {l:?}"); unsafe { Global.deallocate(p, l) } }
}
#[derive(Debug, Clone, PartialEq)] struct D(&'static str); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
pub fn main() {
    let c = Count(Cell::new(0));
    { let mut v = Vec::new_in(&c); for i in 0..9u32 { v.push(i); } println!("{v:?} {} {}", v.len(), v[3]); v[1] = 50; v.remove(0); v.insert(2, 7); println!("{:?} {:?} {}", v, v.iter().max(), v.capacity()); v.shrink_to_fit(); for x in &v { print!("{x} "); } for x in &mut v { *x += 1; } println!("{v:?}"); v.sort(); println!("{v:?}"); }
    { let mut v = Vec::with_capacity_in(2, &c); v.push(D("a")); v.push(D("b")); v.push(D("c")); let w = v.clone(); println!("{}", v == w); v.pop(); v.truncate(1); let mut i = w.into_iter(); println!("{:?}", i.next()); println!("{:?}", i.next_back()); }
    { let mut v = Vec::new_in(&c); v.extend((0..5u8).filter(|x| x % 2 == 0)); v.extend_from_slice(&[9; 9]); println!("{v:?} {}", v.capacity()); }
    { let mut v = Vec::with_capacity_in(9, &c); v.push(()); v.push(()); println!("{} {}", v.len(), v.capacity()); }
    println!("{}", c.0.get());
}
}

mod part_dm {
use std::alloc::*; use std::ptr::NonNull; use std::cell::Cell;
struct Say<'a>(&'a Cell<i32>); impl Drop for Say<'_> { fn drop(&mut self) { println!("allocator gone"); } }
unsafe impl Allocator for Say<'_> { fn allocate(&self, l: Layout) -> Result<NonNull<[u8]>, AllocError> { self.0.set(self.0.get() + 1); System.allocate(l) } unsafe fn deallocate(&self, p: NonNull<u8>, l: Layout) { println!("free"); self.0.set(self.0.get() - 1); unsafe { System.deallocate(p, l) } } }
struct D(&'static str); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
pub fn main() { let c = Cell::new(0);
  for i in 0..2 { let b = Box::new_in(D("x"), Say(&c)); if i == 0 { drop(*b); println!("after"); } else { drop(b); println!("whole"); } }
  { let b = Box::new_in(D("y"), Say(&c)); let d = *b; println!("{} {}", d.0, c.get()); } println!("{}", c.get());
  { let mut b = Box::new_in(D("z"), Say(&c)); *b = D("w"); b.0 = "v"; println!("{}", b.0); }
}
}

mod part_ga {
use std::alloc::{GlobalAlloc, Layout, System};
mod mi { use std::ffi::c_void; extern "C" { pub fn mi_malloc_aligned(n: usize, a: usize) -> *mut c_void; pub fn mi_free(p: *mut c_void); pub fn mi_realloc_aligned(p: *mut c_void, n: usize, a: usize) -> *mut c_void; } }
struct Mi; struct Wrap<A>(A);
unsafe impl GlobalAlloc for Mi {
  #[inline] unsafe fn alloc(&self, l: Layout) -> *mut u8 { unsafe { mi::mi_malloc_aligned(l.size(), l.align()) as *mut u8 } }
  #[inline] unsafe fn dealloc(&self, p: *mut u8, _l: Layout) { unsafe { mi::mi_free(p as *mut _) } }
  #[inline] unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 { unsafe { mi::mi_realloc_aligned(p as *mut _, n, l.align()) as *mut u8 } }
}
fn checked(p: *mut u8) -> *mut u8 { p }
unsafe impl<A: GlobalAlloc> GlobalAlloc for Wrap<A> { unsafe fn alloc(&self, l: Layout) -> *mut u8 { if l.size() == 0 { return std::ptr::null_mut(); } unsafe { self.0.alloc(l) } } unsafe fn dealloc(&self, p: *mut u8, l: Layout) { unsafe { self.0.dealloc(p, l) } } }
#[global_allocator] static A: Wrap<System> = Wrap(System);
pub fn main() { let mut v = vec![1, 2]; v.push(3); println!("{v:?} {}", String::from("x") + "y"); }
}

fn main() {
    part_bj::main();
    part_vj::main();
    part_dm::main();
    part_ga::main();
}
