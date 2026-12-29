use std::fmt; use std::ops::*;
#[derive(Clone, Copy, PartialEq, Debug)] struct D { s: i64 }
impl Neg for D { type Output = D; fn neg(self) -> D { D { s: -self.s } } }
impl Not for &D { type Output = bool; fn not(self) -> bool { self.s == 0 } }
impl fmt::Display for D { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { let (sign, abs) = if self.s < 0 { ("-", -*self) } else { ("", *self) }; write!(f, "{sign}PT{}S", abs.s) } }
struct Delayed<I>(I);
impl<'a, I: Iterator<Item = B> + Clone, B: std::borrow::Borrow<i32>> fmt::Display for Delayed<I> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { let mut r = String::new(); for x in self.0.clone() { fmt::Write::write_fmt(&mut r, format_args!("{}", x.borrow()))?; } f.pad(&r) } }
#[derive(Clone)] struct It(i32); impl Iterator for It { type Item = i32; fn next(&mut self) -> Option<i32> { self.0 -= 1; if self.0 > 0 { Some(self.0) } else { None } } }
struct Date; impl Date { fn format<'a>(&self, n: i32) -> Delayed<It> { Delayed(It(n)) } fn list<I, B>(&self, i: I) -> Delayed<I> where I: Iterator<Item = B> + Clone, B: std::borrow::Borrow<i32> { Delayed(i) } }
fn main() {
    let d = D { s: 4 };
    println!("{} {:?} {} {}", -d, -d, !&d, -(-d));
    println!("{} {:>6}| {}", Date.format(4), Date.format(3), Date.list([1, 2].iter()));
    println!("{}", Date.format(3).to_string());
}
