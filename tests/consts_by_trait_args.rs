// Constants of an `impl<T> Kernel<T> for Add`: of the type alone nobody knows what T is.
trait Ops: Copy { fn mul<const S: i32>(self, m: i32) -> Self; fn add(self, b: Self) -> Self; fn sub(self, b: Self) -> Self; }
impl Ops for i32 { fn mul<const S: i32>(self, m: i32) -> i32 { ((self * m) + (1 << S >> 1)) >> S } fn add(self, b: i32) -> i32 { self + b } fn sub(self, b: i32) -> i32 { self - b } }
impl Ops for f64 { fn mul<const S: i32>(self, m: i32) -> f64 { self * m as f64 / S as f64 } fn add(self, b: f64) -> f64 { self + b } fn sub(self, b: f64) -> f64 { self - b } }
trait Kernel<T: Ops> {
    const ADD: fn(T, T) -> T;
    const SUB: fn(T, T) -> T;
    const NEUTRAL: Option<T> = None;
    fn kernel<const A: i32, const B: i32>(p0: T, p1: T, m: (i32, i32)) -> (T, T) {
        let t = Self::ADD(p1, p0);
        let (a, out0) = (p0.mul::<A>(m.0), t.mul::<B>(m.1));
        let out1 = Self::SUB(a, out0);
        let f = Self::ADD;
        (out0, f(out1, Self::NEUTRAL.unwrap_or(out1).mul::<A>(1)))
    }
}
struct Add; struct Sub;
impl<T: Ops> Kernel<T> for Add { const ADD: fn(T, T) -> T = T::add; const SUB: fn(T, T) -> T = T::sub; }
impl<T: Ops> Kernel<T> for Sub { const ADD: fn(T, T) -> T = T::sub; const SUB: fn(T, T) -> T = T::add; const NEUTRAL: Option<T> = None; }
fn all<T: Ops + std::fmt::Debug>(a: T, b: T) {
    println!("{:?} {:?}", Add::kernel::<2, 3>(a, b, (100, 200)), Sub::kernel::<2, 3>(a, b, (100, 200)));
    println!("{:?}", <Add as Kernel<T>>::ADD(a, b).mul::<1>(3));
}
trait Wide<T> { const N: usize; const NAME: &'static str; const LIST: [usize; 2] = [Self::N, Self::N + 1]; fn n() -> usize { Self::N * 10 } }
impl<T: Copy> Wide<T> for Add { const N: usize = std::mem::size_of::<T>(); const NAME: &'static str = if <Self as Wide<T>>::N > 4 { "wide" } else { "narrow" }; }
impl<T: Copy> Wide<T> for Vec<T> { const N: usize = 1 + std::mem::size_of::<T>(); const NAME: &'static str = "own"; }
fn wide<T: Copy, W: Wide<T>>() -> (usize, &'static str, [usize; 2], usize) { (W::N, W::NAME, W::LIST, W::n()) }
fn main() {
    all(3, 4);
    all(3.5, 4.5);
    println!("{} {} {}", <Add as Wide<u8>>::N, <Add as Wide<u64>>::N, <Add as Wide<char>>::NAME);
    println!("{:?} {:?} {:?}", wide::<u16, Add>(), wide::<u128, Add>(), wide::<u32, Vec<u32>>());
    struct Room<T: Copy>(T);
    impl<T: Copy> Room<T> { const SIZE: usize = <Add as Wide<T>>::N + 1; const AGAIN: usize = Self::SIZE * <Add as Wide<T>>::N; }
    println!("{:?} {:?}", ([0u8; Room::<u16>::SIZE], [0u8; Room::<u16>::AGAIN]), ([0u8; Room::<u8>::SIZE], [0u8; Room::<u8>::AGAIN]));
    println!("{} {}", Room(1u32).0, Room::<f64>::AGAIN);
    const EIGHT: [u8; <Add as Wide<u64>>::N] = [1; 8];
    println!("{:?} {:?}", EIGHT, [0u8; <Add as Wide<u16>>::N]);
}
