use std::alloc::{realloc, alloc, dealloc, Layout}; use std::mem; use std::ptr;
struct P { d: Box<bool> } impl P { fn new() -> P { P { d: Box::new(false) } } } impl Drop for P { fn drop(&mut self) { assert!(!*self.d, "twice"); *self.d = true; println!("drop"); } }
fn main() { unsafe {
  let mut v = vec![P::new(), P::new()]; let (p, l, c) = (v.as_mut_ptr(), v.len(), v.capacity()); mem::forget(v); println!("{} {}", l, c);
  let q = realloc(p as *mut u8, Layout::array::<P>(c).unwrap(), 8 * mem::size_of::<P>()) as *mut P; q.add(2).write(P::new()); let w = Vec::from_raw_parts(q, 3, 8); println!("{}", w.len()); drop(w); println!("-");
  let a = alloc(Layout::array::<P>(4).unwrap()) as *mut P; for i in 0..3 { a.add(i).write(P::new()); } ptr::copy(a.add(1), a.add(2), 1); a.add(1).write(P::new()); println!("{}", *(*a.add(2)).d);
  let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let _g = Vec::from_raw_parts(a, 2, 4); panic!("x") })); println!("{}", r.is_err());
  let e = alloc(Layout::array::<P>(2).unwrap()) as *mut P; e.write(P::new()); ptr::drop_in_place(e); dealloc(e as *mut u8, Layout::array::<P>(2).unwrap());
} }
