use std::mem::ManuallyDrop; use std::ops::{Deref, DerefMut};
struct ND<T: ?Sized>(ManuallyDrop<T>); impl<T: ?Sized> Deref for ND<T> { type Target = T; fn deref(&self) -> &T { &self.0 } } impl<T: ?Sized> DerefMut for ND<T> { fn deref_mut(&mut self) -> &mut T { &mut self.0 } }
trait Go { fn go(&mut self) -> i32; } impl Go for std::slice::Iter<'_, i32> { fn go(&mut self) -> i32 { *self.next().unwrap() } }
struct H { i: Box<ND<dyn Go>> } impl H { fn g(&mut self) -> i32 { self.i.go() } }
fn main() { let mut h = H { i: Box::new(ND(ManuallyDrop::new([1, 2].iter()))) }; println!("{} {}", h.g(), h.g()); let mut n: ND<i32> = ND(ManuallyDrop::new(3)); *n += 1; let p = &mut *n as *mut i32; unsafe { *p += 1; } println!("{}", *n);
 let b = Box::new(4u64); let r = Box::into_raw(b); unsafe { let l = std::alloc::Layout::new::<u64>(); println!("{} {}", *r, l.size()); drop(Box::from_raw(r)); } let q: *mut ManuallyDrop<Vec<i32>> = Box::into_raw(Box::new(ManuallyDrop::new(vec![1]))); unsafe { (*q).push(2); println!("{:?}", **q); drop(Box::from_raw(q.cast::<Vec<i32>>())); } }
