use std::ops::{Deref, DerefMut};
struct N<T: ?Sized>(Box<T>); impl<T: ?Sized> Deref for N<T> { type Target = T; fn deref(&self) -> &T { &self.0 } } impl<T: ?Sized> DerefMut for N<T> { fn deref_mut(&mut self) -> &mut T { &mut self.0 } }
struct S { b: Box<u8>, o: Box<Option<u8>> } fn up(x: &mut u8) { *x += 1; }
fn main() { let mut m = N(Box::new(5u8)); *m += 1; println!("{}", *m); let mut k = 5u32; let p = &raw mut k; unsafe { *p = 7; } println!("{k}"); let mut s = S { b: Box::new(1), o: Box::new(None) }; up(&mut s.b); up(&mut *s.b); *s.b += 1; { let r: &mut Option<u8> = &mut s.o; *r = Some(4); } println!("{} {:?}", s.b, s.o); let mut b = Box::new(1u8); up(&mut b); println!("{b}"); }
