// An impl for Pin<P> where P leads somewhere: a Box does, whatever is in it.
use std::pin::Pin; use std::ops::{Deref, DerefMut};
trait R { fn pr(&self) -> i32; }
struct S(i32); impl R for S { fn pr(&self) -> i32 { self.0 } }
impl<P> R for Pin<P> where P: Deref { fn pr(&self) -> i32 { 100 } }
fn main() { let b = Box::pin(S(5)); println!("{}", b.pr()); let mut s = S(1); println!("{}", Pin::new(&mut s).pr()); println!("{}", R::pr(&b)); }
