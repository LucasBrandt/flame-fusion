use std::ops::*;
trait N: AsRef<str> + Index<usize, Output = i32> { fn n(&self) -> i32 { self[1] } } struct S(String, Vec<i32>);
impl AsRef<str> for S { fn as_ref(&self) -> &str { &self.0 } } impl AsRef<[i32]> for S { fn as_ref(&self) -> &[i32] { &self.1 } } impl Index<usize> for S { type Output = i32; fn index(&self, i: usize) -> &i32 { &self.1[i] } } impl Index<&str> for S { type Output = String; fn index(&self, _: &str) -> &String { &self.0 } } impl N for S {}
fn a(x: &dyn N) { println!("{} {} {}", x.as_ref(), 0, x.n()); }
fn main() { a(&S("x".into(), vec![4, 5])); }
