use std::pin::{pin, Pin};
trait All { fn set(&self, n: i32) -> &'static str { "all" } fn get_ref(&self) -> &'static str { "all" } }
impl<T> All for T {}
struct S(i32);
mod by_mut { use std::pin::Pin; pub trait All { fn set(&mut self, n: i32) { println!("all {n}"); } } impl<T> All for T {}
  pub fn run() { let mut n = 1; Pin::new(&mut n).set(5); println!("{n}"); let mut b = Box::pin(2); b.set(6); println!("{b}"); b.as_mut().set(7); println!("{b}"); } }
mod by_value { use std::pin::Pin; trait All { fn get(&self) -> i32 { 3 } fn set(self, n: i32) where Self: Sized { println!("all {n}"); } } impl<T> All for T {}
  pub fn run() { let mut n = 1; Pin::new(&mut n).set(5); println!("{n}"); let mut b = Box::pin(2); b.as_mut().set(6); println!("{b}"); let r = &mut b; r.set(8); println!("{b}"); let r = &mut b; let q = &mut *r; let z = &q; println!("{}", z.get());  } }
mod on_what_is_pinned { use std::pin::Pin; trait Tr { fn set(&self, n: i32) { println!("tr {n}"); } } impl Tr for i32 {}
  pub fn run() { let mut n = 1; Pin::new(&mut n).set(5); println!("{n}"); let mut b = Box::pin(2); b.set(6); println!("{b}"); Pin::new(&n).set(7); println!("{n}"); } }
fn main() {
    let mut s = S(1);
    let mut p = Pin::new(&mut s);
    println!("{} {}", p.set(4), p.as_ref().get_ref().0);
    let mut b = Box::pin(3);
    println!("{} {}", b.set(5), b);
    by_mut::run(); by_value::run(); on_what_is_pinned::run();
}
