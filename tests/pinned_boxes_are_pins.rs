// Every way to come by a pinned Box gives one, also where a type parameter stands for it.
use std::pin::Pin; use std::any::*;
trait K { fn k(&self) -> &'static str; }
impl<T> K for Box<T> { fn k(&self) -> &'static str { "box" } } impl<T> K for Pin<Box<T>> { fn k(&self) -> &'static str { "pinbox" } } impl<T> K for Pin<&mut T> { fn k(&self) -> &'static str { "pinmut" } }
fn a<T: K + 'static>(x: T) { println!("{} {} {}", x.k(), type_name::<T>(), type_name_of_val(&x)); }
fn mk() -> Pin<Box<i32>> { Box::pin(3) }
fn main() {
    a(Box::pin(1)); let p: Pin<Box<i32>> = Box::pin(2); println!("{}", p.k()); a(p); a(mk()); a(Pin::new(Box::new(4))); a(Box::into_pin(Box::new(5))); a(Pin::from(Box::new(6))); let q: Pin<Box<i32>> = Box::new(7).into(); a(q);
    a(Box::new(8)); a(Some(1).map(Box::pin).unwrap()); println!("{}", vec![Box::pin(2)][0].k()); a(Pin::into_inner(Box::pin(9)));
    let mut x = 1; println!("{} {}", Pin::new(&mut x).k(), Box::pin(1).k()); let mut b = Box::pin(2); println!("{} {}", b.as_mut().k(), type_name_of_val(&b));
}
