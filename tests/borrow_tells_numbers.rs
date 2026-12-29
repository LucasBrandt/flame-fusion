// Borrow bounds say what a number is.
use std::borrow::Borrow; use std::collections::hash_map::DefaultHasher; use std::hash::*;
trait Equivalent<K: ?Sized> { fn equivalent(&self, k: &K) -> bool; } impl<Q: ?Sized + Eq, K: ?Sized + Borrow<Q>> Equivalent<K> for Q { fn equivalent(&self, k: &K) -> bool { *self == *k.borrow() } }
struct Set<K> { v: Vec<(u64, K)> } fn h<Q: ?Sized + Hash>(q: &Q) -> u64 { let mut s = DefaultHasher::new(); q.hash(&mut s); s.finish() }
impl<K: Hash + Eq> Set<K> { fn add(&mut self, k: K) { self.v.push((h(&k), k)); } fn at<Q: ?Sized + Hash + Equivalent<K>>(&self, q: &Q) -> Option<usize> { let x = h(q); self.v.iter().position(|e| e.0 == x && q.equivalent(&e.1)) } fn raw<Q: ?Sized + Hash + Eq>(&self, q: &Q) -> Option<usize> where K: Borrow<Q> { let x = h(q); self.v.iter().position(|e| e.0 == x && e.1.borrow() == q) } }
fn size<T: Borrow<U>, U>(_: &[T], u: U) -> usize { let _ = u; std::mem::size_of::<U>() }
fn main() { let mut s: Set<u8> = Set { v: vec![] }; s.add(0); s.add(3); println!("{:?} {:?} {:?}", s.at(&3), s.raw(&3), s.at(&4)); let mut t = Set { v: vec![] }; t.add("a".to_string()); println!("{:?} {:?}", t.at("a"), t.raw("a")); println!("{:?}", t.at(&"a".to_string())); let mut u = Set { v: vec![] }; u.add(7i64); println!("{:?}", u.at(&7)); println!("{}", size(&[1u16], 5)); }
