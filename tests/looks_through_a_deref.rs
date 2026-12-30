// Whoever only looks at what is in a Box behind a Deref does not ask for a deref_mut.
use std::ops::*;
struct Mine<T>(T);
impl<T> Deref for Mine<T> { type Target = T; fn deref(&self) -> &T { println!("read"); &self.0 } }
impl<T> DerefMut for Mine<T> { fn deref_mut(&mut self) -> &mut T { println!("write"); &mut self.0 } }
trait W { fn at(&self) -> usize; fn up(&mut self); } impl W for i32 { fn at(&self) -> usize { self as *const i32 as usize } fn up(&mut self) { *self += 1; } }
fn main() { let mut o = Mine(Box::new(3)); println!("{}", o.at() == &*o.0 as *const i32 as usize); o.up(); println!("{}", o.0); let p = o.clone(); println!("{}", p); println!("{}", o.0.at() == o.at()); }
