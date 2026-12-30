// What wraps a T leads to the T and its bounds, whatever the T is a reference to.
use std::panic::AssertUnwindSafe; use std::ops::Deref; use std::rc::Rc; use std::mem::ManuallyDrop;
trait W { fn w(&self) -> String; }
impl W for i64 { fn w(&self) -> String { "w1".to_string() } }
impl<T: W> W for &T { fn w(&self) -> String { format!("w9({})", (&**self).w()) } }
struct My<T>(T);
impl<T> Deref for My<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
fn all<T: W>(a: T, b: T, c: T, d: T) { println!("{} {} {} {}", AssertUnwindSafe(a).w(), My(b).w(), Rc::new(c).w(), ManuallyDrop::new(d).w()); }
fn main() { all(1, 2, 3, 4); all(&1, &2, &3, &4); let r = AssertUnwindSafe(&5i64); println!("{} {}", r.w(), r.0.w()); }
