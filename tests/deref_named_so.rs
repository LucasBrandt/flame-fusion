use std::borrow::*;
use std::ops::*;
use std::rc::Rc;
trait Q {
    fn deref(&self) -> &'static str {
        "Q.deref"
    }
    fn borrow(&mut self) -> &'static str {
        "Q.borrow"
    }
    fn index(&self, _: usize) -> &'static str {
        "Q.index"
    }
    fn deref_mut(&mut self) -> &'static str {
        "Q.mut"
    }
    fn into(&self) -> &'static str {
        "Q.into"
    }
}
impl Q for u8 {}
impl Q for &'static str {}
impl Q for Box<u8> {}
impl Q for Rc<u8> {}
impl Q for Vec<u8> {}
fn a<T: Q + Clone + std::fmt::Debug>(t: T) {
    println!("{:?}", Box::new(t.clone()).deref());
    println!("{:?}", Box::new(Box::new(t.clone())).deref());
    println!("{:?}", Rc::new(t.clone()).deref());
    println!("{:?}", t.deref());
    println!("{:?}", (&t).deref());
    println!("{:?}", (&&t).deref());
    let mut b = Box::new(t.clone());
    println!("{:?}", b.deref_mut());
    let x: &T = t.borrow();
    println!("{:?}", x);
    let y: &T = (&t).borrow();
    println!("{:?}", y);
    let z: T = t.clone().into();
    println!("{:?} {:?}", z, t.index(0));
}
fn main() {
    a(1u8);
    a("x");
    a(Box::new(1u8));
    a(Rc::new(2u8));
    a(vec![1u8]);
}
