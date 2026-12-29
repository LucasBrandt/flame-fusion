// Pin's own methods, whatever it is a Pin of.
use std::pin::{pin, Pin}; use std::marker::PhantomPinned;
struct P { a: i32, _p: PhantomPinned }
struct U { b: i32 }
impl P { fn a(self: Pin<&Self>) -> &i32 { &self.get_ref().a } fn get_ref(&self) -> i32 { -1 } }
impl U { fn b(self: Pin<&mut Self>) -> &mut i32 { &mut self.get_mut().b } fn r(self: Pin<&Self>) -> i32 { self.get_ref().b } fn s(mut self: Pin<&mut Self>) -> i32 { self.as_mut().get_mut().b += 1; let r = self.as_ref(); r.get_ref().b + self.into_ref().get_ref().b } fn u(self: Pin<&mut Self>) -> i32 { unsafe { self.get_unchecked_mut().b } } }
fn main() {
    let p = pin!(P { a: 5, _p: PhantomPinned }); println!("{} {}", p.as_ref().a(), p.get_ref());
    let mut u = U { b: 6 }; *Pin::new(&mut u).b() += 1; println!("{} {} {}", Pin::new(&u).r(), Pin::new(&mut u).s(), Pin::new(&mut u).u());
    let n = Pin::new(&7); println!("{} {}", n.get_ref(), *n); let mut k = 8; *Pin::new(&mut k).get_mut() += 1; println!("{}", k);
    let mut b = Box::pin(3); b.as_mut().set(4); println!("{} {}", b, b.as_ref().get_ref());
    let s: Pin<&str> = Pin::new("abc"); println!("{}", s.get_ref().len());
}
