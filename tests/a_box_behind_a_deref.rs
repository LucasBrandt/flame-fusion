// as_mut and as_ref of a Box or a Pin behind a Deref are its own, and not those of what is in it.
use std::ops::*;
struct Mine<T>(T);
impl<T> Deref for Mine<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
impl<T> DerefMut for Mine<T> { fn deref_mut(&mut self) -> &mut T { &mut self.0 } }
fn main() { more(); 
  let mut m = Mine(Box::new(Some(1))); if let Some(x) = m.as_mut().as_mut() { *x += 1; } println!("a{:?}", m.0);
  let mut m = Box::new(Some(1)); if let Some(x) = m.as_mut().as_mut() { *x += 1; } println!("b{:?}", m);
  let mut m = Mine(Some(1)); if let Some(x) = m.as_mut() { *x += 1; } println!("c{:?}", m.0);
  let mut m = Mine(Mine(Some(1))); if let Some(x) = m.as_mut() { *x += 1; } println!("d{:?}", m.0.0);
  let mut m = Mine(Box::new(Some(1))); if let Some(x) = (**m).as_mut() { *x += 1; } println!("e{:?}", m.0);
  let mut m = Mine(Box::new(5)); *m.as_mut() += 1; println!("f{:?}", m.0); let r = m.as_mut(); *r += 1; println!("g{:?} {}", m.0, m.as_ref());
  let mut m = Some(Box::new(Some(1))); if let Some(x) = m.as_mut().unwrap().as_mut().as_mut() { *x += 1; } println!("h{:?}", m);
}
fn more() { use std::pin::Pin; use std::rc::Rc; use std::borrow::Cow;
  let mut o = Mine(Box::pin(Some(3))); o.as_mut().set(Some(4)); println!("i{:?} {:?}", o.0, o.as_ref().is_some());
  let mut n = 1; let mut o = Mine(Pin::new(&mut n)); o.as_mut().set(4); println!("j{:?}", o.0);
  let o = Mine(Rc::new(Some(3))); println!("k{:?}", o.as_ref().as_ref().map(|x| *x + 1)); let o = Mine(Box::new(vec![1])); println!("l{}", o.as_ref().len());
  let o = Mine(Cow::Borrowed("ab")); println!("m{}", { let s: &str = o.as_ref(); s.len() }); let mut o = Mine(Box::new([1, 2])); o.as_mut()[0] = 5; println!("n{:?}", o.0);
}
