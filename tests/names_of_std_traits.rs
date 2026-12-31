// `Into::into(x)` and its like mean std's trait, whatever else x has by that name.
use std::fmt;
#[derive(Debug, PartialEq, PartialOrd, Eq, Ord, Hash)]
struct S(u8);
impl S {
    fn clone(&self) -> S { S(100) }
    fn to_string(&self) -> String { String::from("own") }
    fn into(self) -> u64 { 77 }
    fn next(&mut self) -> Option<u8> { Some(55) }
    fn borrow(&self) -> u8 { 1 }
    fn as_ref(&self) -> u8 { 2 }
    fn eq(&self, _: &S) -> bool { false }
    fn cmp(&self, _: &S) -> u8 { 9 }
    fn len(&self) -> usize { 1234 }
    fn into_iter(self) -> u8 { 5 }
}
impl Clone for S { fn clone(&self) -> S { S(self.0 + 1) } }
impl fmt::Display for S { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "S{}", self.0) } }
impl From<S> for u64 { fn from(s: S) -> u64 { s.0 as u64 } }
impl Iterator for S { type Item = u8; fn next(&mut self) -> Option<u8> { self.0 += 1; if self.0 < 5 { Some(self.0) } else { None } } }
impl AsRef<u8> for S { fn as_ref(&self) -> &u8 { &self.0 } }
impl ExactSizeIterator for S { fn len(&self) -> usize { 5 - self.0 as usize } }
trait Loud { fn to_string(&self) -> String { String::from("loud") } fn into(self) -> u8 where Self: Sized { 0 } fn clone(&self) -> u8 { 0 } fn cmp(&self, _: &Self) -> u8 { 3 } }
impl Loud for u8 {}
mod more {
    use std::convert::TryFrom;
    use std::ops::{Deref, DerefMut};
    #[derive(Debug, Clone, Copy)]
    pub struct W(pub i64, pub [u8; 2]);
    impl W {
        fn into(self) -> &'static str { "own into" }
        fn try_into(self) -> &'static str { "own try_into" }
        fn deref(&self) -> &'static str { "own deref" }
        fn deref_mut(&mut self) -> &'static str { "own deref_mut" }
        fn collect(self) -> &'static str { "own collect" }
        fn max(self) -> &'static str { "own max" }
        fn min(self) -> &'static str { "own min" }
        fn sum(self) -> &'static str { "own sum" }
        fn product(self) -> &'static str { "own product" }
    }
    impl From<W> for i64 { fn from(w: W) -> i64 { w.0 } }
    impl TryFrom<W> for u8 { type Error = String; fn try_from(w: W) -> Result<u8, String> { u8::try_from(w.0).map_err(|e| e.to_string()) } }
    impl Deref for W { type Target = [u8; 2]; fn deref(&self) -> &[u8; 2] { &self.1 } }
    impl DerefMut for W { fn deref_mut(&mut self) -> &mut [u8; 2] { &mut self.1 } }
    impl Iterator for W { type Item = i64; fn next(&mut self) -> Option<i64> { if self.0 > 0 { self.0 -= 1; Some(self.0 + 1) } else { None } } }
    pub fn go() {
        let mut w = W(300, [3, 4]);
        println!("{} {}", w.into(), Into::<i64>::into(w));
        let n: i64 = Into::into(w);
        let m: i64 = From::from(w);
        println!("{} {:?} {n} {m}", w.try_into(), TryInto::<u8>::try_into(w));
        let t: Result<u8, _> = TryInto::try_into(w);
        println!("{t:?} {} {:?}", w.deref(), Deref::deref(&w));
        println!("{}", w.deref_mut());
        DerefMut::deref_mut(&mut w)[0] = 9;
        println!("{w:?}");
        let w = W(3, [0, 0]);
        println!("{} {} {}", w.collect(), w.max(), w.min());
        println!("{:?} {:?}", Iterator::max(w), Iterator::min(w));
        println!("{} {} {}", w.sum(), w.product(), <i64 as std::iter::Sum>::sum(w));
        let v: Vec<i64> = FromIterator::from_iter(w);
        println!("{v:?}");
    }
}
mod every {
    trait Every { fn into(self) -> &'static str where Self: Sized { "every into" } fn deref(&self) -> &'static str { "every deref" } fn collect(self) -> u8 where Self: Sized { 0 } }
    impl<T> Every for T {}
    pub fn go() {
        let n: u64 = Into::into(3u8);
        let m: u64 = From::from(4u32);
        println!("{n} {m} {}", 3u8.deref());
        let b = Box::new(5);
        println!("{} {}", std::ops::Deref::deref(&b), Every::deref(&b));
        let v: Vec<u8> = FromIterator::from_iter([1, 2]);
        println!("{v:?}");
    }
}
fn main() {
    more::go();
    every::go();
    let mut s = S(1);
    println!("{:?} {:?}", s.clone(), Clone::clone(&s));
    println!("{:?} {:?}", s.to_string(), ToString::to_string(&s));
    println!("{:?} {:?}", s.next(), Iterator::next(&mut s));
    println!("{:?} {:?}", s.as_ref(), AsRef::<u8>::as_ref(&s));
    println!("{:?} {:?}", S::eq(&s, &S(2)), PartialEq::eq(&s, &S(2)));
    println!("{:?} {:?}", S::cmp(&s, &S(2)), Ord::cmp(&s, &S(2)));
    println!("{:?} {:?}", s.len(), ExactSizeIterator::len(&s));
    println!("{:?}", IntoIterator::into_iter(Clone::clone(&s)).collect::<Vec<u8>>());
    println!("{:?} {:?}", Clone::clone(&s).into(), Into::<u64>::into(s));
    let n = 7u8;
    println!("{} {}", Loud::to_string(&n), ToString::to_string(&n));
    println!("{} {}", Loud::into(n), Into::<u64>::into(n));
    println!("{} {}", Loud::clone(&n), Clone::clone(&n));
    println!("{} {:?}", Loud::cmp(&n, &8), Ord::cmp(&n, &8));
    let m: u64 = Into::into(n);
    println!("{m}");
}
