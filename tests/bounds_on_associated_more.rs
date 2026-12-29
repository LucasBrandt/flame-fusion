use std::fmt::{Debug, Display}; use std::iter::Peekable; use std::ops::Add;
struct Merge<A: Iterator, B: Iterator<Item = A::Item>>(Peekable<A>, Peekable<B>);
impl<A: Iterator<Item: Ord>, B: Iterator<Item = A::Item>> Iterator for Merge<A, B> { type Item = A::Item; fn next(&mut self) -> Option<A::Item> { match (self.0.peek(), self.1.peek()) { (Some(a), Some(b)) => if a <= b { self.0.next() } else { self.1.next() }, (Some(_), None) => self.0.next(), _ => self.1.next() } } }
fn merge<A: IntoIterator<Item: Ord>>(a: A, b: impl IntoIterator<Item = A::Item>) -> Merge<A::IntoIter, impl Iterator<Item = A::Item>> { Merge(a.into_iter().peekable(), b.into_iter().peekable()) }
trait Op { type F: Fn(i32) -> i32; type Out: Display + Default; fn f(&self) -> Self::F; fn out(&self, n: i32) -> Self::Out; } struct Twice; impl Op for Twice { type F = fn(i32) -> i32; type Out = String; fn f(&self) -> fn(i32) -> i32 { |x| x * 2 } fn out(&self, n: i32) -> String { format!("<{n}>") } }
fn run<O: Op<F: Clone, Out: Debug>>(o: O) -> String { let f = o.f().clone(); format!("{:?} {} {:?}", o.out(f(4)), o.out(f(f(1))), O::Out::default()) }
trait Holder { type Items<'a>: Iterator<Item: Into<i64>> where Self: 'a; fn items(&self) -> Self::Items<'_>; fn total(&self) -> i64 { self.items().map(Into::into).sum() } } impl Holder for Vec<i32> { type Items<'a> = std::iter::Copied<std::slice::Iter<'a, i32>>; fn items(&self) -> Self::Items<'_> { self.iter().copied() } }
fn pairs<K: Ord + Copy, I>(it: I) -> Vec<(K, i64)> where I: IntoIterator<Item: Into<(K, i32)>> + Clone, I::IntoIter: DoubleEndedIterator { let mut v: Vec<(K, i64)> = it.clone().into_iter().rev().map(|x| { let (k, n) = x.into(); (k, n as i64) }).collect(); v.sort_by_key(|p| p.0); v }
fn shown() -> impl Iterator<Item: Display + Clone> { (1..4).map(|x| x * x) }
fn add_all<T: Default + Add<U, Output = T>, U>(v: impl IntoIterator<Item: Into<U>>) -> T { v.into_iter().fold(T::default(), |a, x| a + x.into()) }
struct Pipe<S>(Vec<S>); impl<S: Op<Out: Into<String>>> Pipe<S> { fn go(&self, n: i32) -> Vec<String> { self.0.iter().map(|o| o.out(o.f()(n)).into()).collect() } }
#[derive(Clone)] struct Kv(char, i32); impl From<Kv> for (char, i32) { fn from(k: Kv) -> Self { (k.0, k.1) } }
fn main() {
    println!("{:?}", merge([1, 4, 6], vec![2, 4, 9]).collect::<Vec<_>>()); println!("{:?}", merge("ace".chars(), "bd".chars()).collect::<String>()); println!("{}", run(Twice)); println!("{}", vec![1, 2, 3].total()); println!("{:?}", pairs([Kv('b', 2), Kv('a', 1)])); println!("{}", shown().map(|x| format!("{}/{x}", x.clone())).collect::<Vec<_>>().join(" ")); println!("{}", add_all::<f64, f64>([1i32, 2])); println!("{:?}", Pipe(vec![Twice, Twice]).go(5));
}
