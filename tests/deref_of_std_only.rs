use std::ops::*;
use std::rc::Rc;
#[derive(Debug, Clone)]
struct W<T>(T);
impl<T> Deref for W<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
trait Q {
    fn deref(&self) -> &'static str {
        "Q.deref"
    }
}
impl Q for u8 {}
impl Q for Vec<u8> {}
fn main() {
    println!("{:?}", Box::new(1u8).deref());
    println!("{:?}", Rc::new(1u8).deref());
    println!("{:?}", 1u8.deref());
    println!("{:?}", (&1u8).deref());
    println!("{:?}", (&&1u8).deref());
    println!("{:?}", W(1u8).deref());
    println!("{:?}", W(1u8).deref().deref());
    println!("{:?}", Box::new(Box::new(1u8)).deref());
    println!("{:?}", (&mut 1u8).deref());
}
