use std::ops::{Deref, DerefMut};
pub struct G<T, F> where F: FnMut(&mut T) { dropfn: F, value: T }
pub fn guard<T, F>(value: T, dropfn: F) -> G<T, F> where F: FnMut(&mut T) { G { dropfn, value } }
impl<T, F> Deref for G<T, F> where F: FnMut(&mut T) { type Target = T; fn deref(&self) -> &T { &self.value } }
impl<T, F> DerefMut for G<T, F> where F: FnMut(&mut T) { fn deref_mut(&mut self) -> &mut T { &mut self.value } }
impl<T, F> Drop for G<T, F> where F: FnMut(&mut T) { fn drop(&mut self) { (self.dropfn)(&mut self.value); } }
struct Tb { n: usize } impl Tb { fn size(&self) -> usize { self.n } fn grow(&mut self) { self.n += 1; } fn prep(&self, k: usize) -> Result<G<Self, impl FnMut(&mut Self)>, String> { if k > 5 { return Err("big".into()); } Ok(guard(Tb { n: k }, move |t| println!("free {} {}", t.n, k))) } }
fn main() { let mut g = guard(vec![1], |v| println!("drop {:?}", v)); g.push(2); println!("{}", g.len()); let t = Tb { n: 1 }; let mut p = t.prep(3).unwrap(); p.grow(); println!("{} {}", p.size(), t.size()); std::mem::swap(&mut Tb { n: 9 }, &mut p); println!("{}", p.n); println!("{}", t.prep(9).is_err()); }
