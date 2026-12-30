struct E<const N: usize>; impl<const N: usize> E<N> { fn n(&self) -> usize { N } }
const fn sum<const N: usize>(a: [usize; N]) -> usize { let mut i = 0; let mut s = 0; while i < N { s += a[i]; i += 1; } s * 10 + N }
const fn sr<const N: usize>(a: &[usize; N]) -> usize { sum(*a) } const fn sm<const N: usize>(a: &mut [usize; N]) -> usize { a[0] = 7; a[0] + N }
const fn two<const N: usize, const M: usize>(_: [[u8; N]; M]) -> usize { N * 10 + M } const fn t<const N: usize>(x: (usize, [u8; N])) -> usize { x.0 + N }
const fn cat<const A: usize, const B: usize, const C: usize>(a: [u8; A], b: [u8; B]) -> [u8; C] { let mut o = [0; C]; let mut i = 0; while i < A { o[i] = a[i]; i += 1; } while i < A + B { o[i] = b[i - A]; i += 1; } o }
fn main() {
    println!("{}", E::<{ sum([1, 2, 3]) }>.n());
    println!("{}", E::<{ sr(&[1, 2]) }>.n());
    println!("{}", E::<{ let mut a = [1, 2]; sm(&mut a) + a[0] }>.n());
    println!("{}", E::<{ two([[1, 2, 3], [1, 2, 3]]) }>.n());
    println!("{}", E::<{ t((1, [2; 5])) }>.n());
    println!("{}", E::<{ cat::<2, 1, 3>([1, 2], [3])[2] as usize }>.n());
}
