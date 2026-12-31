#!//bin/bash
/* a comment /* in a comment */ first */
[allow(unused, bare_trait_objects)]
// Where a macro call in braces ends, attributes inside a trait, and other things a parser meets once.
use std::io::Write;
trait Shy {
    #![allow(non_camel_case_types)]
    type out;
    fn go() -> u8 { 3 }
}
struct Me;
impl Shy for Me {
    #![allow(non_camel_case_types)]
    type out = u8;
}
struct Split<T: Clone += u8> { t: T }
struct Apart<T: Clone + = u8> { t: T }
macro_rules! outer { ($a:literal) => { inner!($a) } }
macro_rules! inner { ($b:literal) => { concat!("literal ", $b) }; ($($t:tt)*) => { "tokens" } }
macro_rules! bound { ($t:ty) => { "a type" }; (?$t:path) => { "tokens" } }
fn main() -> Result<(), std::io::Error> {
    println!("{}", vec! { 1, 2, 3 }.len());
    let mut list = Vec::new();
    write! { list, "x" }?;
    println!{"one"}
    [0];
    let mut n = 3;
    let p = &mut n;
    println!{"two"}
    *p = 4;
    print!{"three"}
    (list.len(), 1);
    std::println!{""}
    -1;
    &n;
    println!("{} {} {}", n, outer!(-2), outer!(2));
    println!("{} {}", inner!(-2), bound!(?Sized));
    let s: Split<u8> = Split { t: 1 };
    let a: Apart = Apart { t: 2 };
    println!("{} {} {}", s.t, a.t, Me::go());
    assert!{true}
    Ok(())
}
