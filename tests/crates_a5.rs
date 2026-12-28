trait F: Sized { fn floor(self) -> Self; fn two(self, o: Self) -> Self; }
impl F for f64 { fn floor(self) -> Self { Self::floor(self) } fn two(self, o: Self) -> Self { Self::max(self, o) } }
use std::ops::{Not, Shl}; fn no<T: Not<Output = T>>(t: T) -> T { t.not() }
struct Bl(usize); impl Bl { fn inv(self) -> Self { Self(self.0.not()) } }
struct KV { v: Vec<(i32, String)> }
impl<'a> IntoIterator for &'a KV { type Item = (&'a i32, &'a String); type IntoIter = std::vec::IntoIter<(&'a i32, &'a String)>; fn into_iter(self) -> Self::IntoIter { self.v.iter().map(|(a, b)| (a, b)).collect::<Vec<_>>().into_iter() } }
impl KV { fn show(&self) { for (key, value) in self { print!("{} {} ", key, value.len()); } println!(); } }
fn main() { println!("{} {}", F::floor(2.7f64), F::two(1.0, 2.0)); println!("{} {} {}", no(5u8), Bl(0).inv().0, 1u32.shl(3)); KV { v: vec![(1, "a".into())] }.show(); }
