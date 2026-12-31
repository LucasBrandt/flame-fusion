// What a Pin leads to is only cloned with what is in the Pin.
use std::pin::Pin;
use std::rc::Rc;
struct Q(u32);
impl Clone for Q {
    fn clone(&self) -> Self {
        println!("q");
        Q(self.0 + 1)
    }
}
mod a {
    use super::*;
    pub fn run() { let q = Q(2); let a = Pin::new(&q); let b = a.clone(); println!("{} {}", b.0, std::ptr::eq(&*b, &q)); let a = Pin::new(Box::new(Q(2))); let b = a.clone(); println!("{} {}", b.0, a.0); let a = Pin::new(Rc::new(Q(2))); let b = a.clone(); println!("{} {}", b.0, std::ptr::eq(&*a, &*b)); let v = vec![Pin::new(&q)]; let w = v.clone(); println!("{}", w[0].0); let c: Pin<Box<Q>> = Clone::clone(&Box::pin(Q(5))); println!("{}", c.0); let a = Pin::new(&q); let c = Clone::clone(&a); println!("{}", c.0); let o = Some(Pin::new(&q)); println!("{}", o.clone().unwrap().0); println!("{}", o.as_ref().cloned().unwrap().0); }
}
mod b {
    use super::*;
    pub fn run() { let q = Q(2); let a = &q; let c = Clone::clone(&a); println!("{}", c.0); let a = Pin::new(&q); let c = <Pin<&Q> as Clone>::clone(&a); println!("{}", c.0);  let c: Pin<&Q> = Clone::clone(&a); println!("{}", c.0); let c = [a].to_vec(); println!("{}", c[0].0); let c = vec![a; 2]; println!("{}", c[0].0); }
}
mod c {
use std::pin::Pin; use std::rc::Rc;
struct Plain(u32);
struct Q(u32);
impl Clone for Box<Plain> { fn clone(&self) -> Self { println!("cl"); Box::new(Plain(3)) } }
impl Clone for Q { fn clone(&self) -> Self { println!("q"); Q(3) } }
pub fn run() { 
  let a = Pin::new(Box::new(Box::new(Plain(2)))); let b = a.clone(); println!("{}", b.0);
  let a = Pin::new(Box::new(Q(2))); let b = a.clone(); println!("{}", b.0);
  let a = Pin::new(Rc::new(Q(2))); let b = a.clone(); println!("{}", b.0);
  let q = Q(2);
  let a = Pin::new(&q); let b = a.clone(); println!("{}", b.0);
  let a = Pin::new(Box::new(Plain(2))); let b: Pin<Box<Plain>> = a.clone(); println!("{}", b.0);
}
}
fn main() {
    a::run();
    b::run();
    c::run();
}
