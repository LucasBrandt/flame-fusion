use std::fmt::Debug;
use std::rc::Rc;
struct Own<T: ?Sized>(u8, T);
struct Named<T: ?Sized> {
    n: u8,
    x: T,
}
trait Shape {
    fn area(&self) -> i32;
}
struct Sq(i32);
impl Shape for Sq {
    fn area(&self) -> i32 {
        self.0 * self.0
    }
}
fn main() {
    let c: Box<Own<[i32]>> = Box::new(Own(1, [1, 2]));
    println!("{} {}", c.0, c.1.len());
    let c: Rc<Own<dyn Debug>> = Rc::new(Own(2, "x"));
    println!("{} {:?}", c.0, &c.1);
    let c: &Named<dyn Shape> = &Named { n: 3, x: Sq(4) };
    println!("{} {}", c.n, c.x.area());
    let c: Box<Named<[u8]>> = Box::new(Named { n: 4, x: [9; 3] });
    println!("{} {:?} {}", c.n, &c.x, std::mem::size_of_val(&*c));
}
