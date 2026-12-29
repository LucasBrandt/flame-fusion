use std::borrow::{Borrow, BorrowMut};
trait P: BorrowMut<[usize]> { fn len(&self) -> usize { self.borrow().len() } fn bump(&mut self) { let s = self.borrow_mut(); for x in s.iter_mut() { *x += 1; } s[0] += s.len(); } fn first(&self) -> usize { let b: &[usize] = self.borrow(); b[0] } }
impl P for Box<[usize]> {} impl P for Vec<usize> {} impl<const K: usize> P for [usize; K] {}
struct W<T>(T); impl<T: P> W<T> { fn k(&self) -> usize { self.0.len() } fn all(&self) -> usize { self.0.borrow().iter().sum() } }
trait Q: Borrow<str> { fn len(&self) -> usize { self.borrow().len() * 10 } } impl Q for String {} impl Q for &str {}
fn q<T: Q>(t: T) -> usize { t.len() } fn r<T: AsRef<[u8]>>(t: T) -> usize { t.as_ref().len() }
trait L { fn len(&self) -> usize; } impl<const N: usize> L for [u8; N] { fn len(&self) -> usize { 1000 } }
fn main() { let mut a = W([1, 2, 3]); println!("{} {} {}", a.k(), a.all(), a.0.first()); a.0.bump(); println!("{:?}", a.0); let mut v = W(vec![4, 5]); v.0.bump(); println!("{} {} {:?}", v.k(), v.all(), v.0); let b = W(vec![7usize].into_boxed_slice()); println!("{} {}", b.k(), b.all()); println!("{} {}", q("abc".to_string()), q("ab")); println!("{} {}", r([1u8, 2]), L::len(&[1u8, 2])); }
