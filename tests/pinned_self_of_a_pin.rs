// A self: Pin<&mut Self> comes from what is pinned, and that may be a Pin itself.
use std::pin::Pin; use std::task::*; use std::future::Future; use std::ops::DerefMut;
trait R { fn pr(self: Pin<&mut Self>, n: i32) -> Poll<i32>; fn len(&self) -> usize { 1 } }
struct S(i32); impl R for S { fn pr(mut self: Pin<&mut Self>, n: i32) -> Poll<i32> { self.0 += n; Poll::Ready(self.0) } fn len(&self) -> usize { 7 } }
impl<P> R for Pin<P> where P: DerefMut<Target: R> { fn pr(self: Pin<&mut Self>, n: i32) -> Poll<i32> { self.as_deref_mut().pr(n + 100) } }
impl<T: R + Unpin + ?Sized> R for &mut T { fn pr(mut self: Pin<&mut Self>, n: i32) -> Poll<i32> { Pin::new(&mut **self).pr(n + 1000) } }
impl<T: R + Unpin + ?Sized> R for Box<T> { fn pr(mut self: Pin<&mut Self>, n: i32) -> Poll<i32> { Pin::new(&mut **self).pr(n + 10000) } }
fn go<T: R>(mut t: T) -> Poll<i32> { let p = unsafe { Pin::new_unchecked(&mut t) }; p.pr(1) }
fn main() {
    let mut s = S(1); println!("{:?}", go(Pin::new(&mut s))); println!("{:?} {}", go(&mut s), s.0); println!("{:?}", go(Box::new(S(1)))); println!("{:?}", go(Box::pin(S(1)))); println!("{:?}", go(S(1)));
    let mut b = Box::pin(S(5)); println!("{:?} {:?} {}", b.as_mut().pr(1), Pin::new(&mut b).pr(1), b.len());
}
