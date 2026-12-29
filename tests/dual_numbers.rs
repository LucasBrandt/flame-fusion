// generic arithmetic written the way numeric code does: traits with consts, polynomials, dual numbers, fixed point
use std::collections::HashMap; use std::fmt::{Debug, Display}; use std::iter::{Product, Sum}; use std::ops::*;
trait Num: Copy + Default + PartialOrd + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self> + Neg<Output = Self> + Sum + for<'a> Sum<&'a Self> + From<i8> { const ONE: Self; fn sqrt(self) -> Self; fn powi(self, n: u32) -> Self { (0..n).fold(Self::ONE, |a, _| a * self) } }
impl Num for f64 { const ONE: f64 = 1.0; fn sqrt(self) -> f64 { f64::sqrt(self) } }
impl Num for f32 { const ONE: f32 = 1.0; fn sqrt(self) -> f32 { f32::sqrt(self) } }
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)] struct Dual<T> { v: T, d: T }
impl<T: Num> Dual<T> { fn var(v: T) -> Self { Dual { v, d: T::ONE } } }
impl<T: Num> From<i8> for Dual<T> { fn from(n: i8) -> Self { Dual { v: n.into(), d: T::default() } } }
impl<T: Num> Add for Dual<T> { type Output = Self; fn add(self, o: Self) -> Self { Dual { v: self.v + o.v, d: self.d + o.d } } }
impl<T: Num> Add<T> for Dual<T> { type Output = Self; fn add(self, o: T) -> Self { Dual { v: self.v + o, d: self.d } } }
impl<T: Num> Sub for Dual<T> { type Output = Self; fn sub(self, o: Self) -> Self { self + -o } }
impl<T: Num> Neg for Dual<T> { type Output = Self; fn neg(self) -> Self { Dual { v: -self.v, d: -self.d } } }
impl<T: Num> Mul for Dual<T> { type Output = Self; fn mul(self, o: Self) -> Self { Dual { v: self.v * o.v, d: self.v * o.d + self.d * o.v } } }
impl<T: Num> Mul<T> for Dual<T> { type Output = Self; fn mul(self, k: T) -> Self { Dual { v: self.v * k, d: self.d * k } } }
impl<T: Num> Div for Dual<T> { type Output = Self; fn div(self, o: Self) -> Self { Dual { v: self.v / o.v, d: (self.d * o.v - self.v * o.d) / (o.v * o.v) } } }
impl<T: Num> Sum for Dual<T> { fn sum<I: Iterator<Item = Self>>(it: I) -> Self { it.fold(Self::default(), |a, b| a + b) } }
impl<'a, T: Num> Sum<&'a Dual<T>> for Dual<T> { fn sum<I: Iterator<Item = &'a Self>>(it: I) -> Self { it.copied().sum() } }
impl<T: Num> Num for Dual<T> { const ONE: Self = Dual { v: T::ONE, d: T::ONE }; fn sqrt(self) -> Self { let r = self.v.sqrt(); Dual { v: r, d: self.d / (r + r) } } }
#[derive(Clone, Debug, PartialEq)] struct Poly<T>(Vec<T>);
impl<T: Num> Poly<T> { fn eval<U: Num + From<T>>(&self, x: U) -> U { self.0.iter().rev().fold(U::default(), |a, &c| a * x + U::from(c)) } fn diff(&self) -> Self { self.0.iter().enumerate().skip(1).map(|(i, &c)| c * T::from(i as i8)).collect() } }
impl<T> FromIterator<T> for Poly<T> { fn from_iter<I: IntoIterator<Item = T>>(it: I) -> Self { Poly(it.into_iter().collect()) } }
impl<T: Num> Mul for &Poly<T> { type Output = Poly<T>; fn mul(self, o: &Poly<T>) -> Poly<T> { let mut r = vec![T::default(); self.0.len() + o.0.len() - 1]; for (i, &a) in self.0.iter().enumerate() { for (j, &b) in o.0.iter().enumerate() { r[i + j] = r[i + j] + a * b; } } Poly(r) } }
impl<T: Num> Mul<T> for &Poly<T> { type Output = Poly<T>; fn mul(self, k: T) -> Poly<T> { self.0.iter().map(|&c| c * k).collect() } }
impl<T: Num> Mul<Poly<T>> for Poly<T> { type Output = Poly<T>; fn mul(self, o: Poly<T>) -> Poly<T> { &self * &o } }
impl<T: Num> Product for Poly<T> { fn product<I: Iterator<Item = Self>>(it: I) -> Self { it.fold(Poly(vec![T::ONE]), |a, b| a * b) } }
fn newton<T: Num, F: Fn(Dual<T>) -> Dual<T>>(f: F, mut x: T, n: usize) -> T { for _ in 0..n { let y = f(Dual::var(x)); x = x - y.v / y.d; } x }
fn norm<T: Num>(v: &[T]) -> T { v.iter().map(|&x| x * x).sum::<T>().sqrt() }
fn mean<T: Num>(v: &[T]) -> Option<T> { let mut n = T::default(); for _ in v { n = n + T::ONE; } if v.is_empty() { None } else { Some(v.iter().sum::<T>() / n) } }
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)] struct Fixed<const N: u32>(i64);
impl<const N: u32> Fixed<N> { const UNIT: i64 = 1 << N; fn new(x: f64) -> Self { Fixed((x * Self::UNIT as f64).round() as i64) } fn to<const M: u32>(self) -> Fixed<M> { if M > N { Fixed(self.0 << (M - N)) } else { Fixed(self.0 >> (N - M)) } } }
impl<const N: u32> Mul for Fixed<N> { type Output = Self; fn mul(self, o: Self) -> Self { Fixed((self.0 as i128 * o.0 as i128 >> N) as i64) } } impl<const N: u32> Mul<i64> for Fixed<N> { type Output = Self; fn mul(self, o: i64) -> Self { Fixed(self.0 * o) } } impl<const N: u32> Add for Fixed<N> { type Output = Self; fn add(self, o: Self) -> Self { Fixed(self.0 + o.0) } }
impl<const N: u32> Display for Fixed<N> { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { Display::fmt(&(self.0 as f64 / Self::UNIT as f64), f) } } impl<const N: u32> Debug for Fixed<N> { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "{}q{N}", self.0) } }
fn main() {
    println!("{:?}", Dual::var(3.0) * Dual::var(3.0) + 1.0); println!("{:?}", (Dual::var(2.0f32) * 2.0).sqrt()); println!("{:?}", Dual::var(2.0).powi(3));
    println!("{:.10} {:.6}", newton(|x| x * x - Dual::from(2), 1.0, 6), newton(|x| x * x * x - x * 2.0 + Dual::from(-5), 2.0f32, 8));
    let p = Poly(vec![1.0, -2.0, 3.0]); println!("{} {:?} {:?} {:?}", p.eval(2.0), p.diff(), &p * &p, &p * 2.0); println!("{:?}", [1.0, 2.0].map(|r| Poly(vec![-r, 1.0])).into_iter().product::<Poly<_>>());
    println!("{} {:?} {:?}", norm(&[3.0, 4.0]), norm(&[Dual::var(3.0), 4.into()]), mean(&[1.0f32, 2.0, 6.0])); println!("{:?} {:?}", mean::<f64>(&[]), mean(&[Dual::var(1.0), Dual::from(3)]));
    let a = Fixed::<8>::new(1.5); println!("{} {} {:?} {:>8.3}|{}", a * a, a * 3, a.to::<16>(), a + Fixed::new(0.25), a.to::<0>()); let mut m: HashMap<Fixed<4>, Vec<_>> = HashMap::new(); for x in [0.5, 0.51, 1.0] { m.entry(Fixed::new(x)).or_default().push(x); } let mut k: Vec<_> = m.into_iter().collect(); k.sort_by_key(|e| e.0); println!("{k:?}");
}
