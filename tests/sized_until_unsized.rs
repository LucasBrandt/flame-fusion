use std::rc::Rc;
struct Own<T: ?Sized>(u8, T);
impl<T> Own<T> {
    fn new(x: T) -> Self {
        println!("{}", std::mem::size_of::<T>());
        Own(1, x)
    }
    fn boxed(x: T) -> Box<Self> {
        println!("{}", std::any::type_name::<T>());
        Box::new(Own(2, x))
    }
}
fn mk<T>(x: T) -> Box<T> {
    println!("{}", std::any::type_name::<T>());
    Box::new(x)
}
fn main() {
    let c: &Own<[i32]> = &Own::new([1, 2, 3]);
    println!("{}", c.1.len());
    let c: Box<Own<[i32]>> = Own::boxed([1, 2]);
    println!("{}", c.1.len());
    let c: Rc<Own<[i32]>> = Rc::new(Own::new([1, 2]));
    println!("{}", c.1.len());
    let m: Box<[i32]> = mk([1, 2]);
    println!("{}", m.len());
    let m: Box<dyn Fn() -> i32> = mk(|| 3);
    println!("{}", m());
    more();
}
trait Tr {
    fn f(&self) -> i32;
}
impl Tr for u8 {
    fn f(&self) -> i32 {
        *self as i32
    }
}
fn all<T: Tr>(x: T) -> Vec<Box<T>> {
    println!("{}", std::mem::size_of::<T>());
    vec![Box::new(x)]
}
fn opt<T>(x: T) -> Option<Box<T>> {
    println!("{}", std::any::type_name::<T>());
    Some(Box::new(x))
}
#[test]
fn t() {}
pub fn more() {
    let b: Box<dyn Tr> = mk(7u8);
    println!("{}", b.f());
    println!("{}", all(3u8)[0].f());
    let r: &dyn Tr = &*mk(8u8);
    println!("{}", r.f());
    let s: Box<Own<dyn Tr>> = Own::boxed(9u8);
    println!("{}", s.1.f());
    println!("{:?}", opt([1u8]).map(|b| b.len()));
    fn give() -> Box<[u16]> {
        mk([1, 2, 3])
    }
    println!("{}", give().len());
    struct H {
        b: Box<dyn Fn(i32) -> i32>,
    }
    let h = H { b: mk(|x| x + 1) };
    println!("{}", (h.b)(2));
}
