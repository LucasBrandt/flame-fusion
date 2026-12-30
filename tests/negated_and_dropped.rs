// What operators of one operand drop, called by their names or not.
use std::ops::*;
#[derive(Debug)] struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
impl Neg for D { type Output = D; fn neg(self) -> D { D(-self.0) } } impl Not for D { type Output = i32; fn not(self) -> i32 { print!("not "); self.0 } }
impl Neg for &D { type Output = i32; fn neg(self) -> i32 { -self.0 } }
struct H<T>(T, D); impl<T: Neg> Neg for H<T> { type Output = T::Output; fn neg(self) -> T::Output { -self.0 } }
fn g<T: Neg>(x: T) -> T::Output { x.neg() } fn n<T: Not>(x: T) -> T::Output { !x }
trait Mine { fn neg(&self) -> u8 { 9 } } impl Mine for str {}
fn main() { println!("{:?}", -D(1)); println!("{:?}", D(2).neg()); println!("{:?}", !D(3)); println!("{:?}", D(4).not()); println!("{:?}", g(H(D(5), D(6)))); println!("{}", n(D(7))); println!("{}", (&D(8)).neg()); println!("{} {} {}", 5i32.neg(), true.not(), 5u8.not()); let _ = D(9).neg(); println!(); D(10).not(); println!("{}", "x".neg());
 let _r = std::panic::catch_unwind(|| { let v = (D(11), -D(12), !D(13), if true { panic!() } else { 1 }); }); println!(); let v: Vec<_> = vec![D(14), D(15)].into_iter().map(Neg::neg).collect(); println!("{v:?}"); }
