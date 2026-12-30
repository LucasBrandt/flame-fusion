// Methods called like operators, for types of std's that lack the operator.
use std::ops::*;
trait Mine { fn neg(&self) -> u8 { 9 } fn not(&self) -> u8 { 8 } fn add(&self, x: i32) -> u8 { 7 } fn shl(&self, x: i32) -> u8 { 6 } fn rem_assign(&mut self, x: i32) -> u8 { 5 } }
impl Mine for str {} impl Mine for String {} impl Mine for Vec<i32> {} impl Mine for u8 {} impl Mine for f64 {} impl Mine for bool {} impl Mine for Option<i32> {} impl Mine for (i32, i32) {} impl Mine for [i32; 2] {} impl Mine for char {} impl Mine for Box<i32> {} struct P; impl Mine for P {}
fn main() { let mut v = vec![1]; println!("{} {} {} {} {}", v.neg(), v.not(), v.add(1), v.shl(1), v.rem_assign(1)); println!("{} {} {}", "x".neg(), "x".not(), "x".add(1));
 let mut s = String::new(); println!("{} {} {} {}", s.neg(), s.not(), s.shl(1), s.rem_assign(1)); println!("{} {}", 5u8.neg(), 5u8.not()); println!("{} {}", 1.5.not(), 1.5.shl(2)); println!("{} {} {}", true.neg(), true.add(1), true.shl(1));
 let mut o = Some(1); println!("{} {} {}", o.neg(), o.not(), o.rem_assign(2)); println!("{} {} {}", (1, 2).neg(), (1, 2).not(), [1, 2].neg()); println!("{} {} {}", 'c'.neg(), 'c'.not(), 'c'.add(1)); println!("{} {} {}", P.neg(), P.not(), P.add(1)); let mut b = Box::new(3); println!("{} {} {}", b.neg(), b.not(), b.add(1)); }
