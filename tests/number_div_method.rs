// `a.div(b)` on numbers, next to operators that the program adds to them.
use std::ops::{Div, Rem, Add, Shl, Mul};
#[derive(Debug, Clone, Copy, PartialEq)] struct M(u32);
impl Rem<M> for usize { type Output = M; fn rem(self, m: M) -> M { M(self as u32 % m.0) } }
impl Div<M> for usize { type Output = u8; fn div(self, m: M) -> u8 { (self as u32 / m.0) as u8 } }
impl Div<M> for f64 { type Output = M; fn div(self, m: M) -> M { M(self as u32 / m.0) } }
impl Add<M> for i32 { type Output = M; fn add(self, m: M) -> M { M(self as u32 + m.0) } }
impl Shl<M> for u8 { type Output = M; fn shl(self, m: M) -> M { M((self as u32) << m.0) } }
fn half<T: Div<usize, Output = T>>(x: T) -> T { x.div(2) }
fn main() {
    let (a, b) = (17usize, 4usize);
    println!("{} {} {}", (a + b).div(8), a.rem(b), a.div(&b));
    println!("{:?} {:?}", a.rem(M(5)), a.div(M(5)));
    println!("{} {:?}", 7.5f64.div(2.0), 7.5f64.div(M(2)));
    println!("{} {:?} {}", 5i32.add(6), 5i32.add(M(6)), 200u8.shl(1));
    println!("{}", half(9usize));
    let r = std::panic::catch_unwind(|| 250u8.shl(9u32)); println!("{}", r.is_err());
    let r = std::panic::catch_unwind(|| i32::MAX.add(1)); println!("{}", r.is_err());
    let z = std::env::args().count() - 1; let r = std::panic::catch_unwind(|| 5usize.div(z)); println!("{}", r.is_err());
}
