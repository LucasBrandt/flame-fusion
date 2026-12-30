// Which of std's iterators it is, also behind a reference in a struct.
trait Pk: Iterator { fn pk<F: FnOnce(&Self::Item) -> bool>(&mut self, f: F) -> Option<Self::Item> where Self: Sized; }
impl<'a, I: Pk> Pk for &'a mut I { fn pk<F: FnOnce(&Self::Item) -> bool>(&mut self, f: F) -> Option<Self::Item> { (*self).pk(f) } }
impl<I: Iterator> Pk for std::iter::Peekable<I> { fn pk<F: FnOnce(&Self::Item) -> bool>(&mut self, f: F) -> Option<Self::Item> { print!("P"); if let Some(r) = self.peek() { if !f(r) { return None; } } self.next() } }
impl<'a, T> Pk for std::slice::Iter<'a, T> { fn pk<F: FnOnce(&Self::Item) -> bool>(&mut self, f: F) -> Option<Self::Item> { print!("S"); let s = self.clone(); if let Some(r) = self.next() { if f(&r) { return Some(r); } *self = s; } None } }
impl<I: Clone + Pk + DoubleEndedIterator> Pk for std::iter::Rev<I> { fn pk<F: FnOnce(&Self::Item) -> bool>(&mut self, f: F) -> Option<Self::Item> { print!("R"); let s = self.clone(); if let Some(r) = self.next() { if f(&r) { return Some(r); } *self = s; } None } }
struct W<'a, I: Iterator, F> { iter: &'a mut I, f: F }
impl<'a, I: Pk, F: FnMut(&I::Item) -> bool> Iterator for W<'a, I, F> { type Item = I::Item; fn next(&mut self) -> Option<I::Item> { self.iter.pk(&mut self.f) } }
trait It: Iterator { fn ptw<F: FnMut(&Self::Item) -> bool>(&mut self, f: F) -> W<'_, Self, F> where Self: Sized + Pk { W { iter: self, f } } }
impl<T: Iterator> It for T {}
fn main() {
    let v = [1, 2, 3, 4, 5, 6];
    let mut r = v.iter().peekable(); println!("{}", r.ptw(|x| **x <= 3).count()); println!("{:?}", r.next());
    let mut r = v.iter(); println!("{}", r.ptw(|x| **x <= 3).count()); println!("{:?}", r.next());
    let mut r = v.iter().rev(); println!("{}", r.ptw(|x| **x >= 3).count()); println!("{:?}", r.next());
}
