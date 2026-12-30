// A field of type Rev<IntoIter<[T; 16]>> says of what the thing was collected into that is reversed for it.
use std::iter::{Peekable, Rev, Skip, Enumerate};
trait Arr { type Item; const N: usize; }
impl<T, const N: usize> Arr for [T; N] { type Item = T; const N: usize = N; }
struct Small<A: Arr> { v: Vec<A::Item> }
struct Into<A: Arr> { v: std::vec::IntoIter<A::Item> }
impl<A: Arr> FromIterator<A::Item> for Small<A> { fn from_iter<I: IntoIterator<Item = A::Item>>(i: I) -> Self { let v: Vec<_> = i.into_iter().collect(); println!("{} of {}", v.len(), A::N); Small { v } } }
impl<A: Arr> IntoIterator for Small<A> { type Item = A::Item; type IntoIter = Into<A>; fn into_iter(self) -> Into<A> { Into { v: self.v.into_iter() } } }
impl<A: Arr> Iterator for Into<A> { type Item = A::Item; fn next(&mut self) -> Option<A::Item> { self.v.next() } }
impl<A: Arr> DoubleEndedIterator for Into<A> { fn next_back(&mut self) -> Option<A::Item> { print!("<{}>", A::N); self.v.next_back() } }
type Spans<'a, R> = [&'a R; 16];
struct FromRoot<'a, R> { spans: Rev<Into<Spans<'a, R>>> }
fn from_root<'a, R>(it: impl Iterator<Item = &'a R>) -> FromRoot<'a, R> { FromRoot { spans: it.collect::<Small<_>>().into_iter().rev() } }
fn twice(n: u8) -> Peekable<Rev<Into<[u8; 4]>>> { (0..n).collect::<Small<_>>().into_iter().rev().peekable() }
fn skipped(n: u8) -> Skip<Into<[u8; 5]>> { let s = (0..n).collect::<Small<_>>().into_iter(); s.skip(1) }
fn count(it: Enumerate<Into<[char; 6]>>) { for (i, c) in it { print!("{i}{c} "); } println!(); }
fn main() {
    let l = [String::from("a"), String::from("b")];
    for s in from_root(l.iter()).spans { println!("{s}"); }
    let mut t = twice(3); println!("{:?}", t.peek()); println!("{:?}", t.next());
    println!("{:?}", skipped(3).collect::<Vec<_>>());
    count("xyz".chars().collect::<Small<_>>().into_iter().enumerate());
    let r: Rev<Into<[i32; 7]>> = vec![1, 2].into_iter().collect::<Small<_>>().into_iter().rev();
    println!("{:?}", r.map(|x| x * 2).collect::<Vec<_>>());
}
