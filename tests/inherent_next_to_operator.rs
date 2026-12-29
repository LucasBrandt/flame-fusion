mod a { use std::ops::{Neg, Sub}; #[derive(Clone, Copy, Debug)] pub struct T(pub i32);
impl T { pub(crate) const fn neg(self) -> T { T(-self.0) } pub const fn abs(self) -> T { if self.0 < 0 { self.neg() } else { self } } fn sub(self, _: T) -> T { T(1000) } pub fn both(self) -> (T, T) { (self.sub(self), self - self) } }
impl Neg for T { type Output = T; fn neg(self) -> T { T(-self.0 * 100) } } impl Sub for T { type Output = T; fn sub(self, o: T) -> T { T(self.0 - o.0) } } }
use a::T;
fn main() { let t = T(3); println!("{:?} {:?} {:?} {:?} {:?}", -t, T(-4).abs(), t - T(1), t.both(), std::ops::Neg::neg(t)); { use std::ops::Sub; println!("{:?}", t.sub(T(2))); } }
