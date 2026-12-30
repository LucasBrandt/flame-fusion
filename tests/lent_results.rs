// `-&f(x)` is what `impl Neg for &M` says, also if only the argument tells that `f` gives an M.
use std::ops::*;
#[derive(Debug, Clone, Copy)] struct M(i32); #[derive(Debug, Clone)] struct V(Vec<i32>);
impl Neg for M { type Output = M; fn neg(self) -> M { print!("negv "); M(-self.0) } } impl Neg for &M { type Output = M; fn neg(self) -> M { print!("negr "); M(-self.0) } }
impl Mul<&M> for &M { type Output = M; fn mul(self, o: &M) -> M { M(self.0 * o.0) } } impl Rem<&M> for &M { type Output = M; fn rem(self, _: &M) -> M { print!("remrr "); *self } } impl Rem<&M> for M { type Output = M; fn rem(self, _: &M) -> M { print!("remvr "); self } }
impl Neg for &V { type Output = V; fn neg(self) -> V { V(self.0.iter().map(|x| -x).collect()) } } impl Mul<&V> for &V { type Output = V; fn mul(self, _: &V) -> V { self.clone() } }
fn sq<T>(x: &T) -> T where for<'a> &'a T: Mul<&'a T, Output = T> { x * x }
fn plain<T: Copy>(x: &T) -> T { *x } fn vec1<T>(x: T) -> Vec<T> { vec![x] }
fn main() { let m = M(2); let v = V(vec![1]);
  println!("{:?}", -&sq(&m)); println!("{:?}", &sq(&m) % &m); println!("{:?}", sq(&m) % &m); println!("{:?}", -&plain(&m)); println!("{:?}", -&vec1(m)[0]); println!("{:?}", -&*&sq(&m)); println!("{:?}", -&{ sq(&m) });
  println!("{:?}", -&sq(&v)); let k = sq(&m); println!("{:?}", -&k); println!("{:?}", -(&(sq(&m), 1).0)); }
