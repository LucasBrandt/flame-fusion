// Bounds on operators for numbers that nobody knows yet, in a Box and not.
use std::ops::*; use std::fmt::*;
struct Probe<T>(T); trait Yes { fn say(&self) -> &str { "yes" } } trait No { fn say(&self) -> &str { "no" } } 
impl<T: Neg> Yes for &Probe<T> {} impl<T> No for Probe<T> {}
struct P2<T>(T); impl<T: Add<Output = T>> Yes for &P2<T> {} impl<T> No for P2<T> {}
impl<T: Not> Yes for &P3<T> {} impl<T> No for P3<T> {} struct P3<T>(T);
fn main() { println!("{} {} {}", (&&P3(1.5)).say(), (&&P3(1)).say(), (&&P3(Box::new(true))).say()); println!("{} {} {}", (&&Probe(Box::new(1))).say(), (&&Probe(Box::new(1i32))).say(), (&&P2(Box::new(1i32))).say()); let p = &&Probe(Box::new(2i64)); println!("{}", p.say()); }
