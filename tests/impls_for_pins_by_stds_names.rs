// The same with a method that std has by that name too.
use std::pin::Pin; use std::ops::{Deref, DerefMut};
trait R { fn len(&self) -> i32; }
struct S(i32); impl R for S { fn len(&self) -> i32 { self.0 } }
impl<P> R for Pin<P> where P: Deref { fn len(&self) -> i32 { 100 } }
fn main() { let b = Box::pin(S(5)); println!("{}", b.len()); let mut s = S(1); println!("{}", Pin::new(&mut s).len()); println!("{}", R::len(&b)); }
