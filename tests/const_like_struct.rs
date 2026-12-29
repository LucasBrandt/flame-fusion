// An associated constant and a tuple struct of the same name.
struct B(i32);
trait T { const Z: i32; const W: i32 = 4; fn z() -> i32 { Self::Z + Self::W } }
impl T for B { const Z: i32 = 3; }
impl B { const Q: i32 = 5; fn q(&self) -> i32 { Self::Q + self.0 } }
impl T for i32 { const Z: i32 = 30; }
struct Q(i32);
mod zz { #[derive(Debug)] pub struct Z(pub i32); pub struct W(pub i32); pub fn f() -> i32 { Z(1).0 + W(1).0 } pub mod in_here { #[derive(Debug)] pub struct Deep(pub u8); } }
use zz::in_here;
fn of<X: T>(_: X) -> i32 { X::Z * X::W }
fn main() {
    println!("{} {} {} {} {} {}", B::Z, <B as T>::Z, B::Q, B::W, zz::f(), Q(1).0 + B(1).0);
    println!("{} {} {} {} {} {}", B::z(), B(1).q(), i32::Z, <i32 as T>::W, of(B(1)), of(1));
    println!("{:?} {:?} {:?}", zz::Z(1), [1, 2].map(zz::Z), Some(3).map(in_here::Deep));
}
