// The program's own operators by the name of their trait, with an impl for each kind of argument.
use std::ops::{Mul, Add, Index, AddAssign}; use std::cmp::PartialEq;
#[derive(Debug, Clone, Copy)] struct V(f64, f64);
impl Mul<f64> for V { type Output = V; fn mul(self, k: f64) -> V { V(self.0 * k, self.1 * k) } }
impl Mul<V> for V { type Output = f64; fn mul(self, o: V) -> f64 { self.0 * o.0 + self.1 * o.1 } }
impl Mul<&V> for V { type Output = &'static str; fn mul(self, _: &V) -> &'static str { "ref" } }
impl Mul<V> for f64 { type Output = V; fn mul(self, o: V) -> V { V(self * o.0, self * o.1) } }
impl Add<i32> for V { type Output = i32; fn add(self, o: i32) -> i32 { o } } impl Add<u8> for V { type Output = u8; fn add(self, o: u8) -> u8 { o + 1 } }
impl AddAssign<f64> for V { fn add_assign(&mut self, k: f64) { self.0 += k; } } impl AddAssign<(f64, f64)> for V { fn add_assign(&mut self, k: (f64, f64)) { self.0 += k.0; self.1 += k.1; } }
impl Index<usize> for V { type Output = f64; fn index(&self, i: usize) -> &f64 { if i == 0 { &self.0 } else { &self.1 } } } impl Index<char> for V { type Output = f64; fn index(&self, i: char) -> &f64 { if i == 'x' { &self.0 } else { &self.1 } } }
impl PartialEq<f64> for V { fn eq(&self, o: &f64) -> bool { self.0 == *o } } impl PartialEq for V { fn eq(&self, o: &V) -> bool { self.0 == o.0 && self.1 == o.1 } }
fn main() {
    let v = V(1.0, 2.0);
    println!("{:?} {:?} {:?} {:?}", Mul::mul(v, 2.0), Mul::mul(v, v), Mul::mul(v, &v), Mul::mul(2.0, v));
    println!("{:?} {:?} {}", Add::add(v, 5), Add::add(v, 5u8), Add::add(1, 2));
    let mut w = v; AddAssign::add_assign(&mut w, 1.0); AddAssign::add_assign(&mut w, (1.0, 1.0)); println!("{:?}", w);
    println!("{} {}", Index::index(&v, 1), Index::index(&v, 'x')); println!("{} {}", PartialEq::eq(&v, &1.0), PartialEq::eq(&v, &w));
    println!("{:?} {:?}", <V as Mul<_>>::mul(v, 3.0), <V as Mul<_>>::mul(v, w));
}
