// A Pin leads to what is pinned, and not to the &mut or the Box that has it.
use std::pin::Pin;
trait W { fn w(&self) -> String; fn m(&mut self) { } }
impl W for i64 { fn w(&self) -> String { "w1".to_string() } fn m(&mut self) { *self += 1; } }
impl<T: W + ?Sized> W for &mut T { fn w(&self) -> String { format!("w4({})", (&**self).w()) } fn m(&mut self) { (**self).m() } }
impl<T: W> W for &T { fn w(&self) -> String { format!("w9({})", (&**self).w()) } }
fn all<T: W + Unpin>(mk: &mut dyn FnMut() -> T) {
    { let mut r = Box::new(mk()); r.m(); print!("{} {} ", r.w(), (*r).w()); let q = &r; print!("{} ", q.w()); }
    { let mut r = Pin::new(Box::new(mk())); r.m(); print!("{} {} ", r.w(), (*r).w()); }
    { let mut x = mk(); let mut r = Pin::new(&mut x); r.m(); print!("{} {} ", r.w(), (*r).w()); }
    { let mut x = mk(); let r = &mut x; r.m(); print!("{} {} ", r.w(), (*r).w()); }
    { let x = mk(); let r = &x; print!("{} {} ", r.w(), (*r).w()); }
    { let x = mk(); let r = Pin::new(&x); print!("{} {} ", r.w(), (*r).w()); }
    { let mut r = std::panic::AssertUnwindSafe(mk()); r.m(); print!("{} ", r.w()); }
    println!();
}
fn main() {
    all(&mut || 1i64);
    all(&mut || &7i64);
    all(&mut || &&7i64);
    all(&mut || Box::leak(Box::new(7i64)));
    let mut r = Box::new(2i64); r.m(); println!("{} {}", r.w(), r);
    let mut r = Pin::new(Box::new(2i64)); r.m(); println!("{} {}", r.w(), r);
    let mut r = Pin::new(Box::new(&2i64)); r.m(); println!("{} {}", r.w(), r);
    let mut x = 5i64; let mut r = Pin::new(&mut x); r.m(); println!("{} {}", r.w(), r);
    let mut x = &5i64; let mut r = Pin::new(&mut x); r.m(); println!("{} {}", r.w(), r);
}
