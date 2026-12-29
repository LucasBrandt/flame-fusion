// exit: 101
//! Linear algebra over any field, sizes checked at compile time.

use std::array;
use std::cmp::Ordering;
use std::fmt::{self, Debug, Display};
use std::iter::{Product, Sum};
use std::ops::{Add, AddAssign, Deref, Div, Index, IndexMut, Mul, Neg, Sub, SubAssign};

pub trait Zero: Sized + Add<Output = Self> {
    const ZERO: Self;
    fn is_zero(&self) -> bool;
}
pub trait One: Sized + Mul<Output = Self> {
    const ONE: Self;
}
pub trait Field:
    Copy + Zero + One + Sub<Output = Self> + Div<Output = Self> + Neg<Output = Self> + AddAssign + SubAssign + PartialEq + Debug
{
    /// Preference when choosing a pivot; bigger is better.
    fn pivot_weight(&self) -> f64 {
        if self.is_zero() { 0.0 } else { 1.0 }
    }
}

macro_rules! float_field {
    ($($t:ident)+) => {$(
        impl Zero for $t { const ZERO: Self = 0.0; fn is_zero(&self) -> bool { self.abs() < 1e-6 } }
        impl One for $t { const ONE: Self = 1.0; }
        impl Field for $t { fn pivot_weight(&self) -> f64 { self.abs() as f64 } }
    )+};
}
float_field!(f32 f64);

const fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { if a < 0 { -a } else { a } } else { gcd(b, a % b) }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ratio {
    num: i64,
    den: i64,
}

impl Ratio {
    pub const fn new(num: i64, den: i64) -> Ratio {
        assert!(den != 0, "zero denominator");
        let g = gcd(num, den);
        let g = if den < 0 { -g } else { g };
        Ratio { num: num / g, den: den / g }
    }
}

impl From<i64> for Ratio {
    fn from(n: i64) -> Self {
        Ratio::new(n, 1)
    }
}
impl PartialOrd for Ratio {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for Ratio {
    fn cmp(&self, o: &Self) -> Ordering {
        (self.num as i128 * o.den as i128).cmp(&(o.num as i128 * self.den as i128))
    }
}
impl Display for Ratio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.den == 1 { f.pad(&self.num.to_string()) } else { f.pad(&format!("{}/{}", self.num, self.den)) }
    }
}
impl Debug for Ratio {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        Display::fmt(self, f)
    }
}

/// Integers modulo a prime.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub struct Mod<const P: u32>(u32);

impl<const P: u32> Mod<P> {
    fn pow(self, mut e: u32) -> Self {
        let (mut b, mut acc) = (self, Mod(1 % P));
        while e > 0 {
            if e & 1 == 1 {
                acc = acc * b;
            }
            b = b * b;
            e >>= 1;
        }
        acc
    }
}
impl<const P: u32> Debug for Mod<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

macro_rules! binop {
    ([$($g:tt)*] $t:ty {}) => {};
    ([$($g:tt)*] $t:ty { $tr:ident :: $f:ident ($a:ident, $b:ident) => $e:expr; $($rest:tt)* }) => {
        impl<$($g)*> $tr for $t { type Output = $t; fn $f(self, o: $t) -> $t { let ($a, $b) = (self, o); $e } }
        binop!([$($g)*] $t { $($rest)* });
    };
}
binop!([] Ratio {
    Add::add(a, b) => Ratio::new(a.num * b.den + b.num * a.den, a.den * b.den);
    Sub::sub(a, b) => Ratio::new(a.num * b.den - b.num * a.den, a.den * b.den);
    Mul::mul(a, b) => Ratio::new(a.num * b.num, a.den * b.den);
    Div::div(a, b) => Ratio::new(a.num * b.den, a.den * b.num);
});
binop!([const P: u32] Mod<P> {
    Add::add(a, b) => Mod((a.0 + b.0) % P);
    Sub::sub(a, b) => Mod((a.0 + P - b.0) % P);
    Mul::mul(a, b) => Mod((a.0 as u64 * b.0 as u64 % P as u64) as u32);
    Div::div(a, b) => a * b.pow(P - 2);
});

macro_rules! exact_field {
    ([$($g:tt)*] $t:ty, $zero:expr, $one:expr) => {
        impl<$($g)*> Neg for $t { type Output = Self; fn neg(self) -> Self { Self::ZERO - self } }
        impl<$($g)*> AddAssign for $t { fn add_assign(&mut self, o: Self) { *self = *self + o; } }
        impl<$($g)*> SubAssign for $t { fn sub_assign(&mut self, o: Self) { *self = *self - o; } }
        impl<$($g)*> Zero for $t { const ZERO: Self = $zero; fn is_zero(&self) -> bool { *self == Self::ZERO } }
        impl<$($g)*> One for $t { const ONE: Self = $one; }
        impl<$($g)*> Field for $t {}
    };
}
exact_field!([] Ratio, Ratio::new(0, 1), Ratio::new(1, 1));
exact_field!([const P: u32] Mod<P>, Mod(0), Mod(1));

#[derive(Clone, Copy, PartialEq)]
pub struct Matrix<T, const R: usize, const C: usize>([[T; C]; R]);
pub type Vector<T, const N: usize> = Matrix<T, N, 1>;

impl<T, const R: usize, const C: usize> Index<(usize, usize)> for Matrix<T, R, C> {
    type Output = T;
    fn index(&self, (r, c): (usize, usize)) -> &T {
        &self.0[r][c]
    }
}
impl<T, const R: usize, const C: usize> IndexMut<(usize, usize)> for Matrix<T, R, C> {
    fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut T {
        &mut self.0[r][c]
    }
}

impl<T: Field, const R: usize, const C: usize> Matrix<T, R, C> {
    pub fn from_fn(mut f: impl FnMut(usize, usize) -> T) -> Self {
        Matrix(array::from_fn(|r| array::from_fn(|c| f(r, c))))
    }
    pub fn transpose(&self) -> Matrix<T, C, R> {
        Matrix::from_fn(|r, c| self[(c, r)])
    }
    pub fn map<U: Field>(self, f: impl Fn(T) -> U) -> Matrix<U, R, C> {
        Matrix(self.0.map(|row| row.map(&f)))
    }
    /// Reduces to row echelon form; returns the pivot columns and the determinant factor.
    fn eliminate(&mut self) -> (Vec<usize>, T) {
        let mut pivots = vec![];
        let mut det = T::ONE;
        for c in 0..C {
            let r = pivots.len();
            let best = (r..R).max_by(|&a, &b| {
                self[(a, c)].pivot_weight().total_cmp(&self[(b, c)].pivot_weight()).then(b.cmp(&a))
            });
            let Some(p) = best.filter(|&p| !self[(p, c)].is_zero()) else {
                det = T::ZERO;
                continue;
            };
            if p != r {
                self.0.swap(p, r);
                det = -det;
            }
            let lead = self[(r, c)];
            det = det * lead;
            for x in &mut self.0[r] {
                *x = *x / lead;
            }
            let row = self.0[r];
            for (i, other) in self.0.iter_mut().enumerate() {
                let k = other[c];
                if i != r && !k.is_zero() {
                    for (x, &y) in other.iter_mut().zip(row.iter()) {
                        *x -= k * y;
                    }
                }
            }
            pivots.push(c);
        }
        (pivots, det)
    }
    pub fn rank(mut self) -> usize {
        self.eliminate().0.len()
    }
}

impl<T: Field, const N: usize> Matrix<T, N, N> {
    pub fn identity() -> Self {
        Self::from_fn(|r, c| if r == c { T::ONE } else { T::ZERO })
    }
    pub fn trace(&self) -> T {
        (0..N).fold(T::ZERO, |acc, i| acc + self[(i, i)])
    }
    pub fn det(mut self) -> T {
        self.eliminate().1
    }
    pub fn inverse(mut self) -> Option<Self> {
        let mut inv = Self::identity();
        for c in 0..N {
            let p = (c..N).find(|&r| !self[(r, c)].is_zero())?;
            self.0.swap(p, c);
            inv.0.swap(p, c);
            let lead = self[(c, c)];
            for j in 0..N {
                self[(c, j)] = self[(c, j)] / lead;
                inv[(c, j)] = inv[(c, j)] / lead;
            }
            for r in (0..N).filter(|&r| r != c) {
                let k = self[(r, c)];
                for j in 0..N {
                    let (a, b) = (self[(c, j)], inv[(c, j)]);
                    self[(r, j)] -= k * a;
                    inv[(r, j)] -= k * b;
                }
            }
        }
        Some(inv)
    }
    pub fn pow(self, n: u32) -> Self {
        match n {
            0 => Self::identity(),
            n if n % 2 == 0 => (self * self).pow(n / 2),
            n => self * self.pow(n - 1),
        }
    }
}

impl<T: Field, const R: usize, const K: usize, const C: usize> Mul<Matrix<T, K, C>> for Matrix<T, R, K> {
    type Output = Matrix<T, R, C>;
    fn mul(self, o: Matrix<T, K, C>) -> Matrix<T, R, C> {
        Matrix::from_fn(|r, c| (0..K).map(|k| self[(r, k)] * o[(k, c)]).fold(T::ZERO, T::add))
    }
}
impl<T: Field, const R: usize, const C: usize> Add for Matrix<T, R, C> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::from_fn(|r, c| self[(r, c)] + o[(r, c)])
    }
}
impl<T: Field, const N: usize> Sum for Matrix<T, N, N> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::from_fn(|_, _| T::ZERO), |a, b| a + b)
    }
}
impl<T: Field, const N: usize> Product for Matrix<T, N, N> {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::identity(), Mul::mul)
    }
}
impl<T: Field, const N: usize> Deref for Matrix<T, N, 1> {
    type Target = [[T; 1]];
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl<T: Debug, const R: usize, const C: usize> Debug for Matrix<T, R, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let cells: Vec<Vec<String>> = self.0.iter().map(|r| r.iter().map(|x| match f.precision() {
            Some(p) => format!("{x:.p$?}"),
            None => format!("{x:?}"),
        }).collect()).collect();
        let w = cells.iter().flatten().map(String::len).max().unwrap_or(0);
        for (i, row) in cells.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            write!(f, "  [{}]", row.iter().map(|c| format!("{c:>w$}")).collect::<Vec<_>>().join(" "))?;
        }
        Ok(())
    }
}

fn solve<T: Field, const N: usize>(a: Matrix<T, N, N>, b: Vector<T, N>) -> Result<Vector<T, N>, String> {
    let inv = a.inverse().ok_or_else(|| format!("singular {N}x{N} system of rank {}", a.rank()))?;
    Ok(inv * b)
}

fn main() {
    const HALF: Ratio = Ratio::new(-3, -6);
    let q = |n, d| Ratio::new(n, d);
    let hilbert = Matrix::<Ratio, 4, 4>::from_fn(|r, c| q(1, (r + c + 1) as i64));
    println!("{hilbert:?}\ndet {:?}, trace {}", hilbert.det(), hilbert.trace());
    let inv = hilbert.inverse().unwrap();
    println!("{inv:?}\nidentity: {}", inv * hilbert == Matrix::identity());

    let fib = Matrix([[Ratio::ONE, Ratio::ONE], [Ratio::ONE, Ratio::ZERO]]);
    println!("fib(50) = {}", fib.pow(50)[(0, 1)]);
    let rect = Matrix([[q(1, 2), q(2, 3), q(0, 1)], [q(1, 1), q(4, 3), q(-7, 5)]]);
    println!("{:?}\nrank {} {}", rect.transpose() * rect, rect.rank(), rect.transpose().rank());
    println!("{:?}", [q(3, -9), HALF, q(5, 1), q(-1, 3)].iter().max());

    let m = Matrix::<Mod<101>, 3, 3>::from_fn(|r, c| Mod(((r * 3 + c) * 17 + 5) as u32 % 101));
    println!("{m:?}\ndet {:?} inverse {:?}", m.det(), m.inverse().is_some());
    let m2 = m + Matrix::identity();
    println!("{:?}", m2.inverse().map(|i| i * m2 == Matrix::identity()));
    println!("{:?}", solve(m, Matrix([[Mod(1)], [Mod(2)], [Mod(3)]])));
    println!("{:?}", solve(m2, Matrix([[Mod(1)], [Mod(2)], [Mod(3)]])).map(|v| v.iter().map(|r| r[0].0).collect::<Vec<_>>()));

    let rot = |a: f64| Matrix([[a.cos(), -a.sin()], [a.sin(), a.cos()]]);
    println!("{:.4?}", rot(0.1) * rot(0.2));
    println!("{:.3?}", std::iter::repeat_n(rot(std::f64::consts::FRAC_PI_8), 4).product::<Matrix<_, 2, 2>>());
    println!("{:?}", (1..=3).map(|i| Matrix([[i as f64, 0.5], [0.0, 1.0 / i as f64]])).sum::<Matrix<f64, 2, 2>>());
    let single = Matrix([[2.0f32, 1.0], [1.0, 3.0]]).inverse().unwrap().map(f64::from).map(|x| (x * 1e4).round() / 1e4);
    println!("{single:?}");
    println!("{:?}", solve(Matrix([[1.0, 2.0], [2.0, 4.0]]), Matrix([[1.0], [2.0]])));
    println!("sizes {} {}", size_of::<Matrix<Ratio, 2, 3>>(), size_of_val(&m));
    let _ = q(1, 2) / q(0, 7);
}
