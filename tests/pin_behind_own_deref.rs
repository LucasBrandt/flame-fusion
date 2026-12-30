use std::ops::{Deref, DerefMut};
use std::pin::Pin;
struct Own<T>(Box<T>);
impl<T> Deref for Own<T> {
    type Target = T;
    fn deref(&self) -> &T {
        println!("deref");
        &self.0
    }
}
impl<T> DerefMut for Own<T> {
    fn deref_mut(&mut self) -> &mut T {
        println!("deref_mut");
        &mut self.0
    }
}
#[derive(Debug)]
struct S {
    a: i32,
}
impl S {
    fn show(self: Pin<&Self>) -> i32 {
        self.a + 1
    }
}
fn main() {
    let mut p = Pin::new(Own(Box::new(S { a: 4 })));
    println!("{}", p.as_ref().get_ref().a);
    let r: &S = p.as_ref().get_ref();
    println!("{:?}", r);
    let q = p.as_ref();
    println!("{:?} {}", q.get_ref(), q.show());
    p.as_mut().get_mut().a = 6;
    println!("{}", p.a);
    println!("{}", Pin::get_ref(p.as_ref()).a);
    let mut n = Pin::new(Own(Box::new(7)));
    println!("{}", n.as_ref().get_ref());
    *n.as_mut().get_mut() += 1;
    n.set(*n + 1);
    println!("{}", *n);
}
