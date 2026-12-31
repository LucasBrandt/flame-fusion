mod a { use crate::b::*; fn hid() -> i32 { 1 } pub fn a1() -> i32 { hid() } }
mod b { use crate::a::*; fn hid() -> i32 { 2 } pub fn b1() -> i32 { hid() + a1() } }
mod c { use crate::a::*; pub fn c1(hid: Vec<i32>) -> i32 { let n = hid.len(); fn inner() -> i32 { 3 } (n as i32) + inner() + a1() } pub mod hid2 {} pub fn c2() -> i32 { crate::d::hid() } }
mod d { pub use crate::a::*; pub use crate::b::*; pub use crate::e::*; }
mod e { pub fn hid() -> i32 { 7 } }
fn main() { println!("{} {} {}", b::b1(), c::c1(vec![1, 2]), c::c2()); }
