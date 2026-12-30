// as_mut of a Pin<Box<T>> leads to the T, whether or not that leads on.
use std::ops::*; use std::pin::Pin;
struct Own(u8); impl Deref for Own { type Target = u8; fn deref(&self) -> &u8 { &self.0 } } impl DerefMut for Own { fn deref_mut(&mut self) -> &mut u8 { &mut self.0 } }
fn main() { let mut b = Box::pin(Own(7)); b.as_mut().0 = 8; println!("{}", b.as_ref().0); println!("{}", **b); println!("{}", *b.as_ref().get_ref().deref()); }
