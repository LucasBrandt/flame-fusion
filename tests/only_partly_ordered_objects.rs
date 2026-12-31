// Trait objects that have a PartialOrd and no Ord.
use std::cmp::Ordering;
trait Sh {
    fn a(&self) -> i32;
}
struct C(i32);
impl Sh for C {
    fn a(&self) -> i32 {
        self.0
    }
}
impl PartialEq for dyn Sh {
    fn eq(&self, o: &dyn Sh) -> bool {
        self.a() == o.a()
    }
}
impl PartialOrd for dyn Sh {
    fn partial_cmp(&self, o: &dyn Sh) -> Option<Ordering> {
        print!("p ");
        self.a().partial_cmp(&o.a())
    }
}
fn b(x: i32) -> Box<dyn Sh> {
    Box::new(C(x))
}
fn lt<T: PartialOrd + ?Sized>(x: &T, y: &T) -> bool {
    x < y
}
fn main() {
    let (p, q) = (b(1), b(2));
    println!("{}", *p < *q);
    println!("{}", p < q);
    let (p, q) = (b(1), b(2));
    println!("{}", lt(&p, &q));
    let (p, q) = (b(1), b(2));
    println!("{}", lt(&*p, &*q));
    println!("{}", vec![b(1), b(2)] < vec![b(1), b(3)]);
    println!("{}", Some(b(1)) <= Some(b(1)));
    println!("{}", (b(1), 2) > (b(1), 1));
}
