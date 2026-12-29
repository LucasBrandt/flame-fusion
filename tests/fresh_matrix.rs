use std::array;
use std::fmt::{self, Debug, Display};
use std::ops::{Add, AddAssign, Index, IndexMut, Mul, Neg, Sub};

trait Zero: Sized {
    const ZERO: Self;
}
trait One: Sized {
    const ONE: Self;
}

macro_rules! numbers {
    ($($t:ty => $z:expr, $o:expr);* $(;)?) => {
        $(impl Zero for $t { const ZERO: Self = $z; }
          impl One for $t { const ONE: Self = $o; })*
    };
}
numbers! { i32 => 0, 1; i64 => 0, 1; f64 => 0.0, 1.0; u8 => 0, 1 }

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Matrix<T, const R: usize, const C: usize>([[T; C]; R]);

type Square<T, const N: usize> = Matrix<T, N, N>;
type Column<T, const N: usize> = Matrix<T, N, 1>;

impl<T: Zero + Copy, const R: usize, const C: usize> Matrix<T, R, C> {
    const CELLS: usize = R * C;

    fn zero() -> Self {
        Matrix([[T::ZERO; C]; R])
    }

    fn from_fn(mut f: impl FnMut(usize, usize) -> T) -> Self {
        Matrix(array::from_fn(|r| array::from_fn(|c| f(r, c))))
    }

    fn transpose(&self) -> Matrix<T, C, R> {
        Matrix::from_fn(|r, c| self[(c, r)])
    }

    fn map<U, F: Fn(T) -> U>(self, f: F) -> Matrix<U, R, C> {
        Matrix(self.0.map(|row| row.map(&f)))
    }

    fn row(&self, r: usize) -> &[T; C] {
        &self.0[r]
    }

    fn cells(&self) -> impl Iterator<Item = &T> + '_ {
        self.0.iter().flatten()
    }
}

impl<T: Zero + One + Copy, const N: usize> Square<T, N> {
    fn identity() -> Self {
        Self::from_fn(|r, c| if r == c { T::ONE } else { T::ZERO })
    }

    fn trace(&self) -> T
    where
        T: Add<Output = T>,
    {
        (0..N).map(|i| self[(i, i)]).fold(T::ZERO, |a, b| a + b)
    }

    fn pow(self, mut e: u32) -> Self
    where
        T: Mul<Output = T> + AddAssign,
    {
        let mut base = self;
        let mut acc = Self::identity();
        while e > 0 {
            if e & 1 == 1 {
                acc = acc * base;
            }
            base = base * base;
            e >>= 1;
        }
        acc
    }
}

impl<const N: usize> Square<f64, N> {
    fn lu(mut self) -> Option<(Self, [usize; N], f64)> {
        let mut perm: [usize; N] = array::from_fn(|i| i);
        let mut sign = 1.0;
        for k in 0..N {
            let pivot = (k..N).max_by(|&a, &b| self[(a, k)].abs().total_cmp(&self[(b, k)].abs()))?;
            if self[(pivot, k)].abs() < 1e-12 {
                return None;
            }
            if pivot != k {
                self.0.swap(pivot, k);
                perm.swap(pivot, k);
                sign = -sign;
            }
            for r in k + 1..N {
                let factor = self[(r, k)] / self[(k, k)];
                self[(r, k)] = factor;
                for c in k + 1..N {
                    self[(r, c)] -= factor * self[(k, c)];
                }
            }
        }
        Some((self, perm, sign))
    }

    fn determinant(self) -> f64 {
        self.lu().map_or(0.0, |(lu, _, sign)| (0..N).fold(sign, |d, i| d * lu[(i, i)]))
    }

    fn solve(self, b: Column<f64, N>) -> Option<Column<f64, N>> {
        let (lu, perm, _) = self.lu()?;
        let mut x = Column::<f64, N>::from_fn(|r, _| b[(perm[r], 0)]);
        for r in 0..N {
            for c in 0..r {
                let t = lu[(r, c)] * x[(c, 0)];
                x[(r, 0)] -= t;
            }
        }
        for r in (0..N).rev() {
            for c in r + 1..N {
                let t = lu[(r, c)] * x[(c, 0)];
                x[(r, 0)] -= t;
            }
            x[(r, 0)] /= lu[(r, r)];
        }
        Some(x)
    }
}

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

impl<T: Add<Output = T> + Copy + Zero, const R: usize, const C: usize> Add for Matrix<T, R, C> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self::from_fn(|r, c| self[(r, c)] + rhs[(r, c)])
    }
}
impl<T: Neg<Output = T> + Copy, const R: usize, const C: usize> Neg for Matrix<T, R, C> {
    type Output = Self;
    fn neg(self) -> Self {
        Matrix(self.0.map(|r| r.map(|x| -x)))
    }
}
impl<T, const R: usize, const C: usize> Sub for Matrix<T, R, C>
where
    Self: Add<Output = Self> + Neg<Output = Self>,
{
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        self + -rhs
    }
}
impl<T, const R: usize, const K: usize, const C: usize> Mul<Matrix<T, K, C>> for Matrix<T, R, K>
where
    T: Mul<Output = T> + AddAssign + Copy + Zero,
{
    type Output = Matrix<T, R, C>;
    fn mul(self, rhs: Matrix<T, K, C>) -> Self::Output {
        let mut out = Matrix::zero();
        for r in 0..R {
            for c in 0..C {
                for k in 0..K {
                    out[(r, c)] += self[(r, k)] * rhs[(k, c)];
                }
            }
        }
        out
    }
}
impl<const R: usize, const C: usize> Mul<Matrix<f64, R, C>> for f64 {
    type Output = Matrix<f64, R, C>;
    fn mul(self, m: Matrix<f64, R, C>) -> Matrix<f64, R, C> {
        m.map(|x| x * self)
    }
}

impl<T: Display, const R: usize, const C: usize> Display for Matrix<T, R, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, row) in self.0.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            f.write_str("|")?;
            for x in row {
                f.write_str(" ")?;
                x.fmt(f)?;
            }
            f.write_str(" |")?;
        }
        Ok(())
    }
}
impl<T: Debug, const R: usize, const C: usize> Debug for Matrix<T, R, C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Matrix<{R}x{C}>")?;
        f.debug_list().entries(self.0.iter()).finish()
    }
}

fn main() {
    let a = Matrix([[1, 2, 3], [4, 5, 6]]);
    let b = a.transpose();
    println!("{a}\n{b:>3}");
    println!("{}", a * b);
    println!("{:?}", b * a);
    println!("cells {} {}", Matrix::<i32, 2, 3>::CELLS, a.cells().sum::<i32>());
    let fib = Matrix([[1i64, 1], [1, 0]]).pow(50);
    println!("fib50 {} trace {}", fib[(0, 1)], fib.trace());
    println!("{:?}", (a - a).row(1));

    let m = Matrix([[2.0, 1.0, -1.0], [-3.0, -1.0, 2.0], [-2.0, 1.0, 2.0]]);
    let rhs = Matrix([[8.0], [-11.0], [-3.0]]);
    println!("det {:.3}", m.determinant());
    let x = m.solve(rhs).unwrap();
    println!("{x:+.4}");
    let check = m * x - rhs;
    println!("residual ok {}", check.cells().all(|e| e.abs() < 1e-9));
    println!("{:6.2}", 0.5 * m);
    println!("{:?}", Matrix([[1.0, 2.0], [2.0, 4.0]]).solve(Matrix([[1.0], [2.0]])));
    let h = Matrix::<f64, 5, 5>::from_fn(|r, c| 1.0 / (r + c + 1) as f64);
    println!("hilbert det {:e}", h.determinant());
    println!("{}", Square::<u8, 3>::identity().map(|x| if x == 1 { '#' } else { '.' }));
    println!("{}", Matrix::<u8, 2, 2>::identity() == Matrix([[1, 0], [0, 1]]));
}
