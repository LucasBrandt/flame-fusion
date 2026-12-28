use std::ops::{BitOr, Rem, Add, BitOrAssign, Mul};
#[derive(Debug, Clone, Copy)] struct M(u64); #[derive(Debug, Clone, Copy)] struct K(u64);
impl BitOr<M> for u64 { type Output = M; fn bitor(self, m: M) -> M { M(self | m.0) } } impl BitOr<K> for u64 { type Output = K; fn bitor(self, m: K) -> K { K(self | m.0 | 1) } } impl<'a> BitOr<&'a M> for u64 { type Output = u64; fn bitor(self, m: &'a M) -> u64 { self | m.0 } }
impl Rem<M> for usize { type Output = usize; fn rem(self, m: M) -> usize { self % m.0 as usize } } impl BitOrAssign<M> for u64 { fn bitor_assign(&mut self, m: M) { *self |= m.0; } }
struct V<T>(Vec<T>); impl Mul<V<f64>> for f64 { type Output = V<f64>; fn mul(self, v: V<f64>) -> V<f64> { V(v.0.iter().map(|x| x * self).collect()) } }
fn fold(s: u64) -> u64 { let mut x = s; x |= s << 3; x ^= x >> 2; x | 5 } fn w<const N: usize>(p: usize) -> usize { p % N } fn g<T: Rem<Output = T> + Copy>(a: T, b: T) -> T { a % b } fn h<T>(a: T, b: T) -> T where T: BitOr<Output = T> { a | b }
fn main() { println!("{} {} {}", fold(9), w::<8>(17), 17usize % 8); println!("{:?} {:?} {}", 1u64 | M(2), 1u64 | K(4), 1u64 | &M(6)); println!("{} {} {}", 9usize % M(4), g(9usize, 4), h(1u64, 6)); let mut z = 1u64; z |= M(8); z |= 2; println!("{} {}", z, &z | &1); println!("{:?} {}", (2.0 * V(vec![1.5])).0, 2.0 * 1.5f64); let sh = 7u64; println!("{}", (sh as u64) | (sh.rotate_left(3) as u64)); }
