use std::fmt::Debug;
use std::pin::Pin;
trait Shape {
    fn n(&self) -> i32;
}
impl Shape for i32 {
    fn n(&self) -> i32 {
        *self
    }
}
trait Own {
    fn me(&self) -> i32;
}
impl<T: Shape + ?Sized> Own for Pin<Box<T>> {
    fn me(&self) -> i32 {
        self.n() + 100
    }
}
fn main() {
    let p: Pin<Box<i32>> = Box::pin(5);
    println!("{}", p.me());
    let d: Pin<Box<dyn Shape>> = p;
    println!("{} {}", d.n(), d.me());
    let e: Pin<Box<dyn Debug>> = Box::pin(5);
    println!("{:?}", e);
    let l: Vec<Pin<Box<dyn Shape>>> = vec![Box::pin(1), Box::pin(2)];
    println!("{}", l.iter().map(|x| x.me()).sum::<i32>());
}
