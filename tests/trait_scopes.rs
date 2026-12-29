mod num { pub trait NumCast: Sized { fn from<T: Into<i64>>(n: T) -> Option<Self>; } impl NumCast for i32 { fn from<T: Into<i64>>(n: T) -> Option<i32> { let n: i64 = n.into(); if n > 100 { None } else { Some(n as i32) } } }
  pub trait Text { fn trim(&self) -> usize; fn total(&self) -> i32 { 1 } } impl Text for str { fn trim(&self) -> usize { self.len() } } impl Text for String { fn trim(&self) -> usize { self.len() + 1000 } } impl<T> Text for Vec<T> { fn trim(&self) -> usize { 7 } }
  pub trait Other { fn total(&self) -> i32 { 2 } } impl Other for str {} impl Other for i32 {}
  pub trait Any2 { fn len(&self) -> usize { 99 } fn describe(&self) -> &'static str { "any2" } } impl<T: ?Sized> Any2 for T {}
  pub mod prelude { pub use super::Other as _; pub use super::Text; } }
mod a { pub fn f() -> i32 { i32::from(7u8) } pub fn g() -> usize { let s = String::from(" x "); s.trim().len() } }
mod b { use super::num::prelude::*; pub fn f() -> i32 { "x".total2() } trait T2 { fn total2(&self) -> i32; } impl T2 for str { fn total2(&self) -> i32 { Text::total(self) * 10 + super::num::Other::total(self) } } }
mod c { use super::num::Other; pub fn f() -> i32 { "x".total() } pub fn g() -> i32 { use super::num::NumCast; <i32 as NumCast>::from(5u8).unwrap() } }
mod d { use super::num::Text as _; pub fn f() -> i32 { "x".total() } pub fn g() -> usize { "  y".trim().len() + vec![1].trim() } }
mod e { pub fn f() -> usize { { use super::num::Any2; let _ = true.describe(); } vec![1, 2].iter().len() } pub trait Describe { fn describe(&self) -> &'static str; } impl Describe for i32 { fn describe(&self) -> &'static str { "e" } } pub fn g() -> &'static str { 5.describe() } }
fn main() { println!("{} {} {} {} {} {} {} {} {}", a::f(), a::g(), b::f(), c::f(), c::g(), d::f(), d::g(), e::f(), e::g()); }
