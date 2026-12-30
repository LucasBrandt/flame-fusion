// Closures behind references that functions return, and what is made of them.
use std::fmt::Display;
struct Table<F, G> { f: F, g: G, n: i32 }
impl<F: Fn(i32) -> i32, G: Fn(i32) -> i32> Table<F, G> {
    fn first(&self) -> &impl Fn(i32) -> i32 { &self.f }
    fn pair(&self) -> (&F, &G) { (&self.f, &self.g) }
    fn made(&self) -> impl Fn(i32) -> i32 + '_ { move |x| (self.f)((self.g)(x)) + self.n }
}
fn both<'a>(f: &'a impl Fn(i32) -> i32) -> [&'a dyn Fn(i32) -> i32; 2] { [f, f] }
fn adder(n: i32) -> Option<impl Fn(i32) -> i32> { Some(move |x| x + n) }
fn giver() -> fn(i32) -> Box<dyn Fn(i32) -> i32> { |n| Box::new(move |x| x * n) }
fn words<'a>(s: &'a str) -> impl Fn() -> &'a str { move || s }
fn boxed<'a>(k: &'a mut Vec<i32>) -> &'a mut (impl FnMut(i32) + 'a) { Box::leak(Box::new(move |x| k.push(x))) }
struct Later<T: Iterator> { it: T, last: Option<T::Item> }
impl<T: Iterator<Item = X>, X: Display + Clone> Later<T> { fn go(&mut self) -> Option<&X> { self.last = self.it.next(); self.last.as_ref() } }
fn main() {
    let t = Table { f: |x| x + 1, g: |x| x * 10, n: 7 };
    let (f, g) = t.pair();
    println!("{} {} {} {}", t.first()(1), f(2), g(3), t.made()(4));
    let v = both(t.first());
    println!("{}", v.iter().map(|h| h(5)).sum::<i32>());
    let a = adder(3).unwrap();
    println!("{} {}", a(1), adder(4).map_or(0, |h| h(1)));
    println!("{} {}", giver()(6)(7), words("abc")().len());
    let mut list = vec![1];
    { let h = boxed(&mut list); h(2); h(3); }
    println!("{:?}", list);
    let mut l = Later { it: "a b c".split(' '), last: None };
    while let Some(x) = l.go() { print!("{x} "); }
    println!("{}", l.last.is_none());
}
