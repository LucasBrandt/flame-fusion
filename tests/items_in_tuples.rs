// What a tuple is made of, told by an impl for the items of an iterator.
use std::iter::Fuse;
pub trait Has<I>: Sized { type C: From<I> + Iterator<Item = Self>; }
pub struct TC<I: Iterator, T: Has<I>> { iter: T::C, _p: std::marker::PhantomData<I> }
pub fn tc<T, I>(iter: I) -> TC<I, T> where I: Iterator + Clone, I::Item: Clone, T: Has<I> { TC { iter: T::C::from(iter), _p: std::marker::PhantomData } }
impl<I: Iterator, T: Has<I>> Iterator for TC<I, T> { type Item = T; fn next(&mut self) -> Option<T> { self.iter.next() } fn count(self) -> usize { self.iter.count() } }
pub struct One<I> { iter: I }
impl<I> From<I> for One<I> { fn from(iter: I) -> Self { One { iter } } }
impl<I: Iterator> Iterator for One<I> { type Item = (I::Item,); fn next(&mut self) -> Option<Self::Item> { self.iter.next().map(|x| (x,)) } }
impl<I: Iterator> Has<I> for (I::Item,) { type C = One<I>; }
pub struct Two<I: Iterator> { item: Option<I::Item>, iter: I, c: One<I> }
impl<I: Iterator + Clone> From<I> for Two<I> { fn from(mut iter: I) -> Self { Two { item: iter.next(), iter: iter.clone(), c: iter.into() } } }
impl<I: Iterator + Clone> From<I> for Two<Fuse<I>> { fn from(iter: I) -> Self { Self::from(iter.fuse()) } }
impl<I, A> Iterator for Two<I> where I: Iterator<Item = A> + Clone, A: Clone { type Item = (A, A);
    fn next(&mut self) -> Option<Self::Item> { if let Some((x,)) = self.c.next() { let z = self.item.clone().unwrap(); Some((z, x)) } else { self.item = self.iter.next(); self.item.clone().and_then(|z| { self.c = self.iter.clone().into(); self.c.next().map(|(x,)| (z, x)) }) } } }
impl<I, A> Has<I> for (A, A) where I: Iterator<Item = A> + Clone, I::Item: Clone { type C = Two<Fuse<I>>; }
#[derive(Clone)] struct Pk; impl Iterator for Pk { type Item = u8; fn next(&mut self) -> Option<u8> { None } }
trait It: Iterator { fn tcs<T>(self) -> TC<Self, T> where Self: Sized + Clone, Self::Item: Clone, T: Has<Self> { tc(self) } }
impl<T: ?Sized> It for T where T: Iterator {}
fn main() {
    let v: Vec<(i32,)> = tc(1..4).collect(); println!("{v:?}");
    let w: Vec<(i32, i32)> = tc(1..4).collect(); println!("{w:?}");
    for (a, b) in tc::<(_, _), _>([5, 6, 7].iter()) { print!("{} ", a + b); }
    println!("{}", tc::<(_, _), _>("abcd".chars()).count());
    let _ = Pk.tcs::<(_, _)>();
}
