mod ops { pub trait Deref { fn deref(&self) -> i32; } impl Deref for i32 { fn deref(&self) -> i32 { self + 1 } } }
use ops::Deref;
fn main() { println!("{}", Deref::deref(&4)); println!("{:?}", [1, 2].iter().map(Deref::deref).collect::<Vec<i32>>()); println!("{}", ops::Deref::deref(&4)); }
