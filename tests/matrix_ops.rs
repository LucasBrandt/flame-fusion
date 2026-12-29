// exit: 101
// Matrices with const generics, operator traits, generic numbers, and an LU decomposition.
use std::fmt::{self, Debug, Display};
use std::iter::{Product, Sum};
use std::ops::{Add, AddAssign, Deref, DerefMut, Div, Index, IndexMut, Mul, MulAssign, Neg, Not, RangeBounds, Bound, Sub, SubAssign};

trait Zero { const ZERO: Self; }
trait One { const ONE: Self; }
macro_rules! consts { ($($t:ty => $z:expr, $o:expr;)*) => { $(impl Zero for $t { const ZERO: Self = $z; } impl One for $t { const ONE: Self = $o; })* } }
consts! { i32 => 0, 1; i64 => 0, 1; f64 => 0.0, 1.0; Frac => Frac { n: 0, d: 1 }, Frac { n: 1, d: 1 }; }

trait Num: Copy + Zero + One + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + AddAssign + PartialEq + Debug {}
impl<T> Num for T where T: Copy + Zero + One + Add<Output = T> + Sub<Output = T> + Mul<Output = T> + AddAssign + PartialEq + Debug {}
trait Field: Num + Div<Output = Self> + Neg<Output = Self> {}
impl<T: Num + Div<Output = T> + Neg<Output = T>> Field for T {}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Frac { n: i64, d: i64 }
const fn gcd(a: i64, b: i64) -> i64 { if b == 0 { a } else { gcd(b, a % b) } }
impl Frac {
    const HALF: Frac = Frac::new(1, 2);
    const fn new(n: i64, d: i64) -> Frac {
        assert!(d != 0, "zero denominator");
        let g = gcd(n.abs(), d.abs());
        let s = if d < 0 { -1 } else { 1 };
        Frac { n: s * n / g, d: s * d / g }
    }
}
impl Add for Frac { type Output = Frac; fn add(self, o: Frac) -> Frac { Frac::new(self.n * o.d + o.n * self.d, self.d * o.d) } }
impl Neg for Frac { type Output = Frac; fn neg(self) -> Frac { Frac { n: -self.n, ..self } } }
impl Sub for Frac { type Output = Frac; fn sub(self, o: Frac) -> Frac { self + -o } }
impl Mul for Frac { type Output = Frac; fn mul(self, o: Frac) -> Frac { Frac::new(self.n * o.n, self.d * o.d) } }
impl Div for Frac { type Output = Frac; fn div(self, o: Frac) -> Frac { Frac::new(self.n * o.d, self.d * o.n) } }
impl AddAssign for Frac { fn add_assign(&mut self, o: Frac) { *self = *self + o; } }
impl PartialOrd for Frac { fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } }
impl Ord for Frac { fn cmp(&self, o: &Self) -> std::cmp::Ordering { (self.n * o.d).cmp(&(o.n * self.d)) } }
impl Display for Frac { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { if self.d == 1 { Display::fmt(&self.n, f) } else { f.pad_integral(self.n >= 0, "", &format!("{}/{}", self.n.abs(), self.d)) } } }
impl Debug for Frac { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "Frac({self})") } }
impl From<i64> for Frac { fn from(n: i64) -> Self { Frac { n, d: 1 } } }
impl<'a> Sum<&'a Frac> for Frac { fn sum<I: Iterator<Item = &'a Frac>>(it: I) -> Frac { it.fold(Frac::ZERO, |a, b| a + *b) } }
impl Product for Frac { fn product<I: Iterator<Item = Frac>>(it: I) -> Frac { it.fold(Frac::ONE, Mul::mul) } }

#[derive(Clone, Copy, PartialEq)]
struct Matrix<T, const R: usize, const C: usize>([[T; C]; R]);
type Square<T, const N: usize> = Matrix<T, N, N>;

impl<T: Num, const R: usize, const C: usize> Matrix<T, R, C> {
    const ROWS: usize = R;
    fn from_fn(mut f: impl FnMut(usize, usize) -> T) -> Self { Matrix(std::array::from_fn(|r| std::array::from_fn(|c| f(r, c)))) }
    fn transpose(&self) -> Matrix<T, C, R> { Matrix::from_fn(|r, c| self[(c, r)]) }
    fn map<U: Num>(self, f: impl Fn(T) -> U) -> Matrix<U, R, C> { Matrix(self.0.map(|row| row.map(&f))) }
    fn row_mut(&mut self, r: usize) -> &mut [T; C] { &mut self.0[r] }
    fn swap_rows(&mut self, a: usize, b: usize) { self.0.swap(a, b) }
    fn cells(&self) -> impl DoubleEndedIterator<Item = ((usize, usize), &T)> { self.0.iter().enumerate().flat_map(|(r, row)| row.iter().enumerate().map(move |(c, x)| ((r, c), x))) }
}
impl<T: Num, const N: usize> Square<T, N> {
    fn identity() -> Self { Self::from_fn(|r, c| if r == c { T::ONE } else { T::ZERO }) }
    fn trace(&self) -> T { let mut t = T::ZERO; for i in 0..N { t += self.0[i][i]; } t }
    fn pow(self, mut e: u32) -> Self {
        let (mut base, mut acc) = (self, Self::identity());
        while e > 0 { if e & 1 == 1 { acc *= base; } base = base * base; e >>= 1; }
        acc
    }
}
impl<T: Field + PartialOrd, const N: usize> Square<T, N> {
    fn lu(mut self) -> Option<(Self, Self, [usize; N], T)> {
        let mut l = Self::identity();
        let mut perm: [usize; N] = std::array::from_fn(|i| i);
        let mut sign = T::ONE;
        let abs = |x: T| if x < T::ZERO { -x } else { x };
        for k in 0..N {
            let p = (k..N).max_by(|&a, &b| abs(self[(a, k)]).partial_cmp(&abs(self[(b, k)])).unwrap())?;
            if self[(p, k)] == T::ZERO { return None; }
            if p != k {
                self.swap_rows(p, k);
                perm.swap(p, k);
                sign = -sign;
                for j in 0..k { let t = l[(k, j)]; l[(k, j)] = l[(p, j)]; l[(p, j)] = t; }
            }
            for i in k + 1..N {
                let f = self[(i, k)] / self[(k, k)];
                l[(i, k)] = f;
                let pivot = self.0[k];
                for (x, p) in self.row_mut(i).iter_mut().zip(pivot) { *x = *x - f * p; }
            }
        }
        Some((l, self, perm, sign))
    }
    fn det(self) -> T { self.lu().map_or(T::ZERO, |(_, u, _, s)| (0..N).fold(s, |a, i| a * u[(i, i)])) }
}
impl<T, const R: usize, const C: usize> Index<(usize, usize)> for Matrix<T, R, C> { type Output = T; fn index(&self, (r, c): (usize, usize)) -> &T { &self.0[r][c] } }
impl<T, const R: usize, const C: usize> IndexMut<(usize, usize)> for Matrix<T, R, C> { fn index_mut(&mut self, (r, c): (usize, usize)) -> &mut T { &mut self.0[r][c] } }
impl<T, const R: usize, const C: usize> Index<usize> for Matrix<T, R, C> { type Output = [T]; fn index(&self, r: usize) -> &[T] { &self.0[r] } }
impl<T: Num, const R: usize, const K: usize, const C: usize> Mul<Matrix<T, K, C>> for Matrix<T, R, K> {
    type Output = Matrix<T, R, C>;
    fn mul(self, o: Matrix<T, K, C>) -> Self::Output { Matrix::from_fn(|r, c| { let mut s = T::ZERO; for k in 0..K { s += self[(r, k)] * o[(k, c)]; } s }) }
}
impl<T: Num, const R: usize, const C: usize> Mul<T> for Matrix<T, R, C> { type Output = Self; fn mul(self, k: T) -> Self { self.map(|x| x * k) } }
impl<const R: usize, const C: usize> Mul<Matrix<f64, R, C>> for f64 { type Output = Matrix<f64, R, C>; fn mul(self, m: Matrix<f64, R, C>) -> Matrix<f64, R, C> { m * self } }
impl<T: Num, const N: usize> MulAssign for Square<T, N> { fn mul_assign(&mut self, o: Self) { *self = *self * o; } }
impl<T: Num, const R: usize, const C: usize> Add<&Matrix<T, R, C>> for &Matrix<T, R, C> { type Output = Matrix<T, R, C>; fn add(self, o: &Matrix<T, R, C>) -> Matrix<T, R, C> { Matrix::from_fn(|r, c| self[(r, c)] + o[(r, c)]) } }
impl<T: Num + SubAssign, const R: usize, const C: usize> SubAssign for Matrix<T, R, C> { fn sub_assign(&mut self, o: Self) { for (a, b) in self.0.iter_mut().flatten().zip(o.0.iter().flatten()) { *a -= *b; } } }
impl<T: Num, const R: usize, const C: usize> Not for Matrix<T, R, C> { type Output = Matrix<T, C, R>; fn not(self) -> Matrix<T, C, R> { self.transpose() } }
impl<T: Display, const R: usize, const C: usize> Display for Matrix<T, R, C> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for (i, row) in self.0.iter().enumerate() {
            if i > 0 { writeln!(f)?; }
            f.write_str("[")?;
            for (j, x) in row.iter().enumerate() {
                if j > 0 { f.write_str(" ")?; }
                match (f.width(), f.precision()) { (Some(w), Some(p)) => write!(f, "{x:w$.p$}")?, (Some(w), None) => write!(f, "{x:>w$}")?, (None, Some(p)) => write!(f, "{x:.*}", p)?, _ => write!(f, "{x}")? }
            }
            f.write_str("]")?;
        }
        Ok(())
    }
}
impl<T: Debug, const R: usize, const C: usize> Debug for Matrix<T, R, C> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{R}x{C} ")?; f.debug_list().entries(self.0.iter()).finish() } }

struct Poly<T>(Vec<T>);
impl<T> Deref for Poly<T> { type Target = Vec<T>; fn deref(&self) -> &Vec<T> { &self.0 } }
impl<T> DerefMut for Poly<T> { fn deref_mut(&mut self) -> &mut Vec<T> { &mut self.0 } }
impl<T: Num> Poly<T> {
    fn at(&self, x: T) -> T { self.iter().rev().fold(T::ZERO, |a, &c| a * x + c) }
    fn slice(&self, r: impl RangeBounds<usize>) -> &[T] {
        let lo = match r.start_bound() { Bound::Included(&a) => a, Bound::Excluded(&a) => a + 1, Bound::Unbounded => 0 };
        let hi = match r.end_bound() { Bound::Included(&a) => a + 1, Bound::Excluded(&a) => a, Bound::Unbounded => self.len() };
        &self[lo..hi.min(self.len())]
    }
}
impl<T: Num> FromIterator<T> for Poly<T> { fn from_iter<I: IntoIterator<Item = T>>(it: I) -> Self { let mut p = Poly(it.into_iter().collect()); while p.last() == Some(&T::ZERO) { p.pop(); } p } }

fn main() {
    let a = Matrix([[1, 2, 3], [4, 5, 6]]);
    println!("{a}\n{:?}\n{}", !a, a * a.transpose());
    println!("{:4}\n{:?}", a.transpose() * a, &a + &a);
    let fib = Matrix([[1i64, 1], [1, 0]]).pow(50);
    println!("{fib} trace {} rows {}", fib.trace(), Matrix::<i64, 2, 5>::ROWS);
    let m = Matrix([[2.0, 1.0, 1.0], [4.0, -6.0, 0.0], [-2.0, 7.0, 2.0]]);
    if let Some((l, u, p, s)) = m.lu() { println!("{l:7.3}\n{u:7.3}\n{p:?} {s} {:?}\n{:.2}", m.det(), l * u); }
    println!("{:.1}", 0.5 * m);
    let h = Square::<Frac, 4>::from_fn(|r, c| Frac::new(1, (r + c + 1) as i64));
    println!("{h:>5}\ndet {} {:?} {:+}", h.det(), Frac::HALF, Frac::HALF);
    let mut z = h; z -= h * Frac::ONE;
    println!("{} {:?}", z == Matrix([[Frac::ZERO; 4]; 4]), Matrix([[1.0, 2.0], [2.0, 4.0]]).lu().is_none());
    println!("{:?}", h.cells().rev().step_by(5).map(|((r, c), x)| (r, c, x.d)).collect::<Vec<_>>());
    println!("{} {}", h[1].iter().sum::<Frac>(), h[2].iter().copied().product::<Frac>());
    let mut p: Poly<i32> = [1, -3, 0, 2, 0, 0].into_iter().collect();
    p.push(1);
    println!("{} {:?} {:?} {:?}", p.at(3), p.slice(1..=2), p.slice(..), p.slice((Bound::Excluded(1), Bound::Unbounded)));
    println!("{}", Matrix([[i32::MAX]]) * Matrix([[2]]));
}
impl SubAssign for Frac { fn sub_assign(&mut self, o: Frac) { *self = *self - o; } }
