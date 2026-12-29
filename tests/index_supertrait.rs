use std::ops::{Index, IndexMut};
struct Rng(u32); impl Rng { fn next(&mut self) -> usize { self.0 = self.0.wrapping_mul(1103515245).wrapping_add(12345); (self.0 >> 16) as usize } }
trait Pick: Index<usize> { fn len(&self) -> usize;
  fn choose(&self, r: &mut Rng) -> Option<&Self::Output> { if self.len() == 0 { None } else { Some(&self[r.next() % self.len()]) } }
  fn weigh<F, B>(&self, f: F) -> Result<u64, &'static str> where F: Fn(&Self::Output) -> B, B: Into<u64> { let mut s = 0u64; for i in 0..self.len() { s += f(&self[i]).into(); } if s == 0 { Err("none") } else { Ok(s) } }
  fn sample(&self, r: &mut Rng, n: usize) -> Samples<'_, Self, Self::Output> where Self::Output: Sized { Samples { s: self, at: (0..n).map(|_| r.next() % self.len()).collect::<Vec<_>>().into_iter(), p: Default::default() } }
  fn arr<const N: usize>(&self, r: &mut Rng) -> Option<[Self::Output; N]> where Self::Output: Clone + Sized { if N > self.len() { return None; } Some(std::array::from_fn(|_| self[r.next() % self.len()].clone())) } }
impl<T> Pick for [T] { fn len(&self) -> usize { self.len() } }
struct Samples<'a, S: ?Sized, T> { s: &'a S, at: std::vec::IntoIter<usize>, p: std::marker::PhantomData<T> }
impl<'a, S: Index<usize, Output = T> + ?Sized + 'a, T: 'a> Iterator for Samples<'a, S, T> { type Item = &'a T; fn next(&mut self) -> Option<&'a T> { self.at.next().map(|i| &self.s[i]) } }
trait PickMut: IndexMut<usize> + Pick { fn choose_mut(&mut self, r: &mut Rng) -> Option<&mut Self::Output> { let n = self.len(); if n == 0 { None } else { Some(&mut self[r.next() % n]) } } fn mix(&mut self, r: &mut Rng, n: usize) -> (&mut [Self::Output], &mut [Self::Output]) where Self::Output: Sized; }
impl<T> PickMut for [T] { fn mix(&mut self, r: &mut Rng, n: usize) -> (&mut [T], &mut [T]) { let l = self.len(); for i in 0..n { let j = r.next() % l; self.swap(i, j); } self.split_at_mut(n) } }
#[derive(Debug, Clone, Copy)] enum Ra { A, B, C } const TABLE: [(Ra, u32); 3] = [(Ra::A, 5), (Ra::B, 6), (Ra::C, 7)];
fn main() { let mut r = Rng(7); println!("{:?}", TABLE.weigh(|t| t.1)); println!("{:?}", TABLE.choose(&mut r).map(|t| t.0)); println!("{:?}", TABLE.sample(&mut r, 2).map(|t| t.0).collect::<Vec<_>>());
  let p = ["a", "b", "c"]; println!("{:?} {:?} {:?}", p.sample(&mut r, 2).collect::<Vec<_>>(), p.arr::<2>(&mut r), p.arr::<4>(&mut r)); let mut v = vec![1, 2, 3, 4]; *v.choose_mut(&mut r).unwrap() += 100; let (a, b) = v.mix(&mut r, 1); a[0] += 1; println!("{a:?} {}", b.len()); println!("{v:?} {:?}", <[i32]>::choose(&[], &mut r)); let mut c: Vec<_> = p.sample(&mut r, 3).copied().collect(); c.sort(); println!("{c:?}"); }
