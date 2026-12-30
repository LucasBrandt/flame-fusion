// What a Box behind a DerefMut of the program's holds is changed: that asks deref_mut each time.
use std::ops::*; use std::pin::Pin;
struct Mine<T>(T);
impl<T> Deref for Mine<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
impl<T> DerefMut for Mine<T> { fn deref_mut(&mut self) -> &mut T { println!("on the way"); &mut self.0 } }
fn main() { let mut o = Mine(Box::pin(Some(3))); o.set(None); println!("{:?}", o.0);
  let mut o = Mine(Box::new(3)); **o = 4; println!("{:?}", o.0); *o = Box::new(5); println!("{:?}", o.0); *o.as_mut() = 6; println!("{:?}", o.0); let r = &mut **o; *r += 1; println!("{:?}", o.0);
  let mut m = Mine(Box::new(Some(1))); m.take(); println!("{:?}", m.0); m.insert(4); println!("{:?}", m.0); if let Some(x) = m.as_mut().as_mut() { *x += 1; } println!("{:?}", m.0); }
