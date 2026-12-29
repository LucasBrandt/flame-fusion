mod mine { pub trait Deref { fn deref(&self) -> i32; } impl Deref for i32 { fn deref(&self) -> i32 { self + 1 } } pub trait From { fn from(self) -> i32; } impl From for u8 { fn from(self) -> i32 { 77 } } }
#[allow(unused)] use mine::{Deref};
fn main() { println!("{}", 4.deref()); println!("{}", (&4).deref()); println!("{}", Deref::deref(&4)); }
