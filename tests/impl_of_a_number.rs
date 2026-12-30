use std::fmt::Debug;
fn g<T: Debug>(t: T) -> impl Debug { (t, 1) }
fn main() { println!("{:?}", g(1)); println!("{:?}", g(g(1))); println!("{:?}", g(g(1u8))); println!("{:?}", g(g(1.5))); let x = g(g("a")); println!("{:?}", x); }
