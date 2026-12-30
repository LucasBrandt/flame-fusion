use std::mem::ManuallyDrop;
use std::ops::Deref;
struct No<T: ?Sized>(ManuallyDrop<T>);
impl<T> No<T> {
    fn new(v: T) -> Self {
        No(ManuallyDrop::new(v))
    }
}
impl<T: ?Sized> Deref for No<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
trait Len {
    fn n(&self) -> usize;
}
struct P(usize);
impl Len for P {
    fn n(&self) -> usize {
        self.0
    }
}
fn main() {
    let a: Box<No<dyn Len>> = Box::new(No(ManuallyDrop::new(P(3))));
    println!("{}", a.n());
    let a: Box<No<dyn Len>> = Box::new(No::new(P(4)));
    println!("{}", a.n());
    let a: Box<No<[u8]>> = Box::new(No::new([1, 2]));
    println!("{}", a.len());
}
