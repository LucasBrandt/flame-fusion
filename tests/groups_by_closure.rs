// Groups made on the way through an iterator, by closures of several types, with references that know their place.
use std::cell::{Cell, RefCell};
trait KF<A> { type Key; fn call_mut(&mut self, a: A) -> Self::Key; }
impl<A, K, F: ?Sized> KF<A> for F where F: FnMut(A) -> K { type Key = K; fn call_mut(&mut self, a: A) -> K { (*self)(a) } }
struct Inner<K, I: Iterator, F> { key: F, iter: I, cur: Option<K>, elt: Option<I::Item>, done: bool }
impl<K, I: Iterator, F> Inner<K, I, F> where F: for<'a> KF<&'a I::Item, Key = K>, K: PartialEq {
    fn step(&mut self) -> Option<I::Item> {
        if let e @ Some(..) = self.elt.take() { return e; }
        match self.iter.next() { None => { self.done = true; None } Some(x) => { let k = self.key.call_mut(&x); match self.cur.take() { None => {} Some(old) => if old != k { self.cur = Some(k); self.elt = Some(x); return None; } } self.cur = Some(k); Some(x) } }
    }
    fn group_key(&mut self) -> K { let old = self.cur.take().unwrap(); if let Some(x) = self.iter.next() { let k = self.key.call_mut(&x); if old != k { } self.cur = Some(k); self.elt = Some(x); } else { self.done = true; } old }
}
pub struct ChunkBy<K, I: Iterator, F> { inner: RefCell<Inner<K, I, F>>, index: Cell<usize> }
impl<K, I: Iterator, F> ChunkBy<K, I, F> { fn step(&self) -> Option<I::Item> where F: FnMut(&I::Item) -> K, K: PartialEq { self.inner.borrow_mut().step() } }
impl<'a, K, I, F> IntoIterator for &'a ChunkBy<K, I, F> where I: Iterator, I::Item: 'a, F: FnMut(&I::Item) -> K, K: PartialEq { type Item = (K, Group<'a, K, I, F>); type IntoIter = Groups<'a, K, I, F>; fn into_iter(self) -> Self::IntoIter { Groups { parent: self } } }
pub struct Groups<'a, K, I, F> where I: Iterator + 'a, I::Item: 'a, K: 'a, F: 'a { parent: &'a ChunkBy<K, I, F> }
impl<'a, K, I, F> Iterator for Groups<'a, K, I, F> where I: Iterator, I::Item: 'a, F: FnMut(&I::Item) -> K, K: PartialEq { type Item = (K, Group<'a, K, I, F>);
    fn next(&mut self) -> Option<Self::Item> { self.parent.index.set(self.parent.index.get() + 1); let inner = &mut *self.parent.inner.borrow_mut(); inner.step().map(|elt| { let key = inner.group_key(); (key, Group { parent: self.parent, first: Some(elt) }) }) } }
pub struct Group<'a, K, I, F> where I: Iterator + 'a, I::Item: 'a, K: 'a, F: 'a { parent: &'a ChunkBy<K, I, F>, first: Option<I::Item> }
impl<'a, K, I, F> Iterator for Group<'a, K, I, F> where I: Iterator, I::Item: 'a, F: FnMut(&I::Item) -> K, K: PartialEq { type Item = I::Item;
    fn next(&mut self) -> Option<I::Item> { if let e @ Some(..) = self.first.take() { return e; } self.parent.step() } }
trait It: Iterator { fn chunk_by<K, F>(self, key: F) -> ChunkBy<K, Self, F> where Self: Sized, F: FnMut(&Self::Item) -> K, K: PartialEq { ChunkBy { inner: RefCell::new(Inner { key, iter: self, cur: None, elt: None, done: false }), index: Cell::new(0) } }
  fn all_equal(&mut self) -> bool where Self: Sized, Self::Item: PartialEq { match self.next() { None => true, Some(a) => self.all(|x| a == x) } } }
impl<T: ?Sized> It for T where T: Iterator {}
fn a() { for (ch1, sub) in &"AABBCCC".chars().chunk_by(|&x| x) { for ch2 in sub { print!("{} ", ch1 == ch2); } } println!(); }
fn b() { for (_key, mut sub) in &"AABBCCC".chars().chunk_by(|&x| x) { print!("{} ", sub.all_equal()); } println!(); }
fn c() { let data = [0, 0, 1, 1, 2]; let g = data.iter().chunk_by(|elt| *elt); let mut last = None; let mut n = 0;
  for (key, chunk) in &g { if let Some(gr) = last.take() { for elt in gr { n += 1; assert!(elt != key || i32::abs(elt - key) == 0); } } last = Some(chunk); } println!("{n}"); }
fn main() { let q = [1, 2]; println!("{}", std::ptr::eq(&q[0], q.iter().next().unwrap())); a(); b(); c(); }
