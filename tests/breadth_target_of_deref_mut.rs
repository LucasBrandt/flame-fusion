use std::ops::{Deref, DerefMut};
trait CastTo { type Target; } impl<T> CastTo for T { type Target = T; }
struct Own<T>(*mut T); impl<T> Own<T> { fn cast<X: CastTo>(self) -> Own<X::Target> { Own(self.0.cast()) } }
struct N<T: ?Sized>(Box<T>); impl<T: ?Sized> Deref for N<T> { type Target = T; fn deref(&self) -> &Self::Target { &self.0 } } impl<T: ?Sized> DerefMut for N<T> { fn deref_mut(&mut self) -> &mut Self::Target { &mut self.0 } }
fn main() { let mut n = N(Box::new(vec![1])); n.push(2); println!("{:?}", *n); let mut m = N(Box::new(5u8)); *m += 1; println!("{}", *m); let mut k = 5u32; let o = Own(&mut k); let p = o.cast::<i32>(); unsafe { *p.0 = -1; } println!("{k}"); }
