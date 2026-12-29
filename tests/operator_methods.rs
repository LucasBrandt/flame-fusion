use std::ops::*; use std::num::NonZero;
struct M(i32); impl Rem<M> for usize { type Output = i32; fn rem(self, m: M) -> i32 { self as i32 % m.0 + 100 } } impl Add<M> for f64 { type Output = f64; fn add(self, m: M) -> f64 { self + m.0 as f64 } }
fn main() { let a = 17usize; let b: usize = 4; println!("{} {} {} {}", a.rem(5), a.rem(M(5)), (a + b).div(8), a.div(NonZero::new(3usize).unwrap())); println!("{} {} {}", 1.5f64.add(2.0), 1.5.add(M(2)), a.add(b)); println!("{} {}", 7u8.bitand(3).bitor(8).bitxor(1), 200u8.checked_add(100).is_none()); let z = 5i32; println!("{} {}", z.neg(), z.sub(&2)); }
