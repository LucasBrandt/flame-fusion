use std::fmt::Debug;
use std::mem::{size_of_val, align_of_val};
struct S<T: ?Sized> { a: u8, b: T }
#[derive(Debug)] #[repr(align(4))] struct Al(u32);
trait Area { fn area(&self) -> u32; }
impl Area for u32 { fn area(&self) -> u32 { *self + 1 } }
impl Area for Al { fn area(&self) -> u32 { self.0 * 2 } }
impl Drop for Al { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    let v = S { a: 1, b: Al(2) };
    let r: &S<dyn Debug> = &v;
    println!("{:?} {}", &r.b, r.a);
    println!("{} {}", size_of_val(r), align_of_val(r));
    let b: Box<S<dyn Area>> = Box::new(S { a: 3, b: 7u32 });
    println!("{} {}", b.b.area(), b.a);
    println!("{} {}", size_of_val(&*b), align_of_val(&*b));
    let c: Box<S<dyn Area>> = Box::new(S { a: 3, b: Al(9) });
    println!("{} {}", c.b.area(), c.a);
    let l: Vec<&S<dyn Area>> = vec![&b, &c];
    for x in &l { println!("{} {} {}", x.b.area(), size_of_val(*x), size_of_val(&x.b)); }
}
