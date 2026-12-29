use std::collections::BTreeMap;
use std::fmt::{self, Display};
use std::iter::{Product, Sum};
use std::ops::{Add, AddAssign, Deref, Index, Mul, MulAssign, Neg, Sub};
use std::rc::Rc;

trait Ring: 'static + Copy + PartialEq + Default + Add<Output = Self> + Mul<Output = Self> + Neg<Output = Self> + AddAssign + Display {
    const ONE: Self;
    fn is_zero(&self) -> bool { *self == Self::default() }
}
impl Ring for i64 { const ONE: i64 = 1; }
impl Ring for f64 { const ONE: f64 = 1.0; fn is_zero(&self) -> bool { self.abs() < 1e-12 } }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash, PartialOrd, Ord)]
struct Mod<const P: u64>(u64);
impl<const P: u64> Mod<P> {
    const fn new(n: u64) -> Self { Mod(n % P) }
    fn pow(self, e: u64) -> Self { if e == 0 { Mod(1) } else { let h = self.pow(e / 2); if e % 2 == 0 { h * h } else { h * h * self } } }
    fn inverse(self) -> Option<Self> { (self.0 != 0).then(|| self.pow(P - 2)) }
}
impl<const P: u64> Add for Mod<P> { type Output = Self; fn add(self, o: Self) -> Self { Mod((self.0 + o.0) % P) } }
impl<const P: u64> Mul for Mod<P> { type Output = Self; fn mul(self, o: Self) -> Self { Mod((self.0 as u128 * o.0 as u128 % P as u128) as u64) } }
impl<const P: u64> Neg for Mod<P> { type Output = Self; fn neg(self) -> Self { Mod((P - self.0) % P) } }
impl<const P: u64> AddAssign for Mod<P> { fn add_assign(&mut self, o: Self) { *self = *self + o } }
impl<const P: u64> Display for Mod<P> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { self.0.fmt(f) } }
impl<const P: u64> Ring for Mod<P> { const ONE: Self = Mod::new(1); }

/// Coefficients by exponent, never zero.
#[derive(Clone, PartialEq, Debug)]
struct Poly<R>(BTreeMap<u32, R>);
impl<R: Ring> Default for Poly<R> { fn default() -> Self { Poly(BTreeMap::new()) } }
impl<R: Ring> Poly<R> {
    fn x() -> Self { Self::term(R::ONE, 1) }
    fn term(c: R, e: u32) -> Self { [(e, c)].into_iter().collect() }
    fn degree(&self) -> Option<u32> { self.0.last_key_value().map(|(e, _)| *e) }
    fn eval(&self, x: R) -> R {
        let mut acc = R::default();
        let mut last = self.degree().unwrap_or(0);
        for (&e, &c) in self.0.iter().rev() {
            for _ in e..last { acc = acc * x; }
            acc += c;
            last = e;
        }
        (0..last).fold(acc, |a, _| a * x)
    }
    fn derivative(&self) -> Self {
        self.0.iter().filter(|(e, _)| **e > 0).map(|(e, c)| (e - 1, (0..*e).map(|_| *c).fold(R::default(), |a, b| a + b))).collect()
    }
}
impl<R: Ring> FromIterator<(u32, R)> for Poly<R> {
    fn from_iter<I: IntoIterator<Item = (u32, R)>>(it: I) -> Self {
        let mut p = Poly::default();
        for (e, c) in it { p.bump(e, c); }
        p
    }
}
impl<R: Ring> Poly<R> {
    fn bump(&mut self, e: u32, c: R) {
        let slot = self.0.entry(e).or_default();
        *slot += c;
        if slot.is_zero() { self.0.remove(&e); }
    }
}
impl<R: Ring> Add<&Poly<R>> for Poly<R> { type Output = Self; fn add(mut self, o: &Self) -> Self { o.0.iter().for_each(|(e, c)| self.bump(*e, *c)); self } }
impl<R: Ring> Neg for &Poly<R> { type Output = Poly<R>; fn neg(self) -> Poly<R> { Poly(self.0.iter().map(|(e, c)| (*e, -*c)).collect()) } }
impl<R: Ring> Sub for &Poly<R> { type Output = Poly<R>; fn sub(self, o: Self) -> Poly<R> { -o + self } }
impl<'a, R: Ring> Mul<&'a Poly<R>> for &Poly<R> { type Output = Poly<R>; fn mul(self, o: &'a Poly<R>) -> Poly<R> { self.0.iter().flat_map(|(a, x)| o.0.iter().map(move |(b, y)| (a + b, *x * *y))).collect() } }
impl<R: Ring> MulAssign for Poly<R> { fn mul_assign(&mut self, o: Self) { *self = &*self * &o } }
impl<R: Ring> Product for Poly<R> { fn product<I: Iterator<Item = Self>>(it: I) -> Self { it.fold(Poly::term(R::ONE, 0), |mut a, b| { a *= b; a }) } }
impl<'a, R: Ring> Sum<&'a Poly<R>> for Poly<R> { fn sum<I: Iterator<Item = &'a Self>>(it: I) -> Self { it.fold(Poly::default(), |a, b| a + b) } }
impl<R: Ring> Index<u32> for Poly<R> { type Output = R; fn index(&self, e: u32) -> &R { self.0.get(&e).unwrap_or_else(|| zero::<R>()) } }
fn zero<R: Ring>() -> &'static R { Box::leak(Box::default()) }
impl<R: Ring> Display for Poly<R> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0.is_empty() { return f.write_str("0"); }
        for (i, (e, c)) in self.0.iter().rev().enumerate() {
            if i > 0 { f.write_str(" + ")?; }
            match (e, *c == R::ONE) { (0, _) => write!(f, "{c}")?, (1, true) => write!(f, "x")?, (1, _) => write!(f, "{c}x")?, (_, true) => write!(f, "x^{e}")?, _ => write!(f, "{c}x^{e}")? }
        }
        Ok(())
    }
}

#[derive(Clone)]
enum Lazy<T> { Now(Rc<T>), Later(Rc<dyn Fn() -> T>) }
impl<T> Lazy<T> {
    fn get(&mut self) -> Rc<T> {
        if let Lazy::Later(f) = self { *self = Lazy::Now(Rc::new(f())); }
        match self { Lazy::Now(v) => v.clone(), Lazy::Later(_) => unreachable!() }
    }
}
struct Shared<T>(Rc<T>);
impl<T> Deref for Shared<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }

fn main() {
    let x = Poly::<i64>::x();
    let p = x.clone() + &Poly::term(1, 0);
    let q = &x - &Poly::term(1, 0);
    println!("({p}) * ({q}) = {}", &p * &q);
    let cube: Poly<i64> = std::iter::repeat_with(|| p.clone()).take(3).product();
    println!("{cube}  d: {}  at 2: {}  deg {:?}", cube.derivative(), cube.eval(2), cube.degree());
    println!("{} {:?} {}", &p - &p, (&p - &p).degree(), [&p, &q, &cube].into_iter().sum::<Poly<_>>());
    println!("{} {}", cube[2], cube[9]);
    type F7 = Mod<7>;
    let m: Poly<F7> = [(0, 3), (2, 5), (2, 2), (4, 10)].into_iter().map(|(e, c)| (e, F7::new(c))).collect();
    println!("{m} | {} | {:?}", &m * &m, (0..7).map(|i| m.eval(Mod(i)).0).collect::<Vec<_>>());
    println!("{:?} {:?}", F7::new(3).inverse(), F7::new(14).inverse());
    println!("{}", Mod::<1_000_000_007>::new(2).pow(1_000_000));
    let f = Poly(BTreeMap::from([(0, 0.5), (3, -2.0)]));
    println!("{f} {:.3} {}", f.eval(1.5), f.derivative());
    let count = Rc::new(std::cell::Cell::new(0));
    let c = count.clone();
    let mut l = Lazy::Later(Rc::new(move || { c.set(c.get() + 1); "made".to_string() }));
    let mut copy = l.clone();
    println!("{} {} {} {}", l.get(), l.get().len(), copy.get(), count.get());
    let s = Shared(Rc::new(vec![3, 1, 2]));
    println!("{:?} {}", s.iter().max(), s.len());
}
