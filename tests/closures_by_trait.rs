// Closures called by way of a trait of the program's, and what they give.
use std::marker::PhantomData;
struct R<T> { n: usize, _t: PhantomData<T> } impl<T> R<T> { fn new() -> Self { R { n: 1, _t: PhantomData {} } } }
trait KeyFn<A> { type Key; fn call_mut(&mut self, a: A) -> Self::Key; }
impl<A, K, F: FnMut(A) -> K + ?Sized> KeyFn<A> for F { type Key = K; fn call_mut(&mut self, a: A) -> K { (*self)(a) } }
struct Inner<I: Iterator, F> { it: I, key: F, last: Option<i32> }
impl<'a, I: Iterator<Item = &'a i32>, F: for<'b> KeyFn<&'b I::Item, Key = i32>> Inner<I, F> { fn step(&mut self) -> Option<(i32, &'a i32)> { let x = self.it.next()?; let k = self.key.call_mut(&x); self.last = Some(k); Some((k, x)) } }
fn main() {
    println!("{}", R::<u8>::new().n);
    let data = [0, 0, 1, 1, 2]; let mut calls = 0;
    let mut g = Inner { it: data.iter(), key: |x: &&i32| { calls += 1; **x + 1 }, last: None };
    while let Some((k, x)) = g.step() { print!("{k}{x}{} ", (x - &k).abs()); assert!(*x != k && i32::abs(x - k) == 1); println!("{:?}", std::ptr::eq(x, &data[0])); }
    println!("{calls}");
}
