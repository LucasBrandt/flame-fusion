#![allow(warnings)]
use std::collections::*;
macro_rules! ask { ($($name:ident: $t:ty = $v:expr;)*) => {$({
    trait Own { fn $name(&mut self) where Self: Sized { print!("ours: "); } }
    impl Own for $t {}
    let mut x: $t = $v; let _ = x.$name(); println!("{} of {} = {}", stringify!($name), stringify!($t), stringify!($v)); })*} }
struct Hold<'a> { c: std::str::Chars<'a>, s: std::slice::Iter<'a, i32>, p: std::iter::Peekable<std::str::Chars<'a>>, v: std::vec::IntoIter<&'a i32> }
type Letters<'a> = std::str::Chars<'a>;
fn chars(s: &str) -> std::str::Chars<'_> { s.chars() }
fn pass<T>(x: T) -> T { x }
fn some<'a>(x: &'a [i32]) -> impl Iterator<Item = &'a i32> { x.iter() }
static ONE: [i32; 2] = [1, 2];
fn main() {
    ask! {
        as_slice: std::vec::IntoIter<&'static i32> = vec![&1, &2].into_iter();
        as_slice: std::slice::Iter<'static, i32> = (&ONE).into_iter();
        as_slice: std::slice::Iter<'static, i32> = ONE.iter();
        as_slice: std::slice::Iter<'static, i32> = pass(ONE.iter());
        as_slice: std::slice::Iter<'static, &'static i32> = Box::leak(vec![&1].into_boxed_slice()).iter();
        as_str: std::str::Chars<'static> = chars("ab");
        as_str: std::str::Chars<'static> = "ab".chars().clone();
        as_str: Letters<'static> = "ab".chars();
        as_str: std::str::Chars<'static> = Some("ab".chars()).unwrap();
        as_slice: std::slice::Iter<'static, i32> = Default::default();
        peek: std::iter::Peekable<std::str::Chars<'static>> = "ab".chars().peekable();
        peek: std::iter::Peekable<std::vec::IntoIter<&'static i32>> = vec![&1].into_iter().peekable();
        as_slice: std::array::IntoIter<&'static i32, 2> = [&1, &2].into_iter();
        as_slice: std::option::IntoIter<&'static i32> = Some(&1).into_iter();
        as_slice: vec_deque::IntoIter<&'static i32> = VecDeque::from(vec![&1]).into_iter();
        as_str: std::str::CharIndices<'static> = "ab".char_indices();
        as_str: std::iter::Rev<std::str::Chars<'static>> = "ab".chars().rev();
    }
    more(); shared::show();
}
fn more() {
    trait Own { fn as_str(&mut self) -> &'static str { "ours" } fn as_slice(&mut self) -> &'static str { "ours" } fn peek(&mut self) -> &'static str { "ours" } }
    impl<I: Iterator> Own for I {}
    let mut v = vec![1]; let mut w = vec![5, 6]; let mut rs = vec![&1, &2];
    let mut h = Hold { c: "xy".chars(), s: v.iter(), p: "z".chars().peekable(), v: rs.clone().into_iter() };
    println!("{:?} {:?} {:?} {:?}", h.c.as_str(), h.s.as_slice(), h.p.peek(), h.v.as_slice());
    println!("{:?}", rs.clone().into_iter().as_slice());
    println!("{:?}", rs.iter().as_slice());
    println!("{:?}", (&rs).into_iter().as_slice());
    println!("{:?}", rs.drain(..).as_slice());
    println!("{:?}", some(&w).as_slice());
    println!("{:?}", w.iter_mut().map(|x| x).as_slice());
    println!("{:?}", w.iter().by_ref().as_slice());
    let mut it: Box<dyn Iterator<Item = char>> = Box::new("ab".chars());
    println!("{:?}", it.as_str());
    let cs: Vec<std::str::Chars> = vec!["q".chars()];
    println!("{:?}", cs.into_iter().map(|c| c.as_str().to_string()).collect::<Vec<_>>());
    let mut z = w.iter().peekable(); z.next();
    println!("{:?} {:?}", z.peek().copied(), 0);
    println!("{:?} {:?}", str::chars("xy").as_str(), <[i32]>::iter(&w).as_slice());
    println!("{:?}", IntoIterator::into_iter(vec![&7]).as_slice());
    println!("{:?}", ["ab"].iter().copied().map(str::chars).map(|mut c| c.as_str().to_string()).collect::<Vec<_>>());
    println!("{:?}", Iterator::peekable(w.iter()).peek());
    struct P { i: <Vec<&'static i32> as IntoIterator>::IntoIter, r: <&'static [i32] as IntoIterator>::IntoIter }
    let mut p = P { i: vec![&ONE[0]].into_iter(), r: ONE[..].into_iter() };
    println!("{:?} {:?}", p.i.as_slice(), p.r.as_slice());
    let mut b: std::slice::Iter<i32> = std::mem::take(&mut p.r);
    println!("{:?}", b.as_slice());
    println!("{:?}", b.by_ref().as_slice());
    fn all<T, I: IntoIterator<Item = T>>(i: I) -> &'static str { i.into_iter().as_slice() }
    println!("{:?}", all(&w));
    let mut bs: Box<[&i32]> = vec![&3, &4].into_boxed_slice();
    println!("{:?}", bs.into_iter().as_slice());
    println!("{:?}", std::iter::once(3).as_slice());
    println!("{:?}", 'a'.to_uppercase().as_str());
    println!("{:?}", std::path::Path::new("a/b").iter().as_str());
}
mod shared {
    trait Own { fn as_str(&self) -> &'static str where Self: Sized { "ours" } fn as_slice(&self) -> &'static str where Self: Sized { "ours" } }
    impl<'a> Own for std::str::Chars<'a> {}
    impl<'a, T> Own for &mut std::slice::Iter<'a, T> {}
    pub fn show() {
        let mut c = "ab".chars();
        println!("{:?} {:?}", c.by_ref().as_str(), c.as_str());
        let v = [1, 2];
        let mut i = v.iter();
        println!("{:?} {:?}", i.as_slice(), i.by_ref().as_slice());
    }
}
