// Sums and products of the program's own, wanted as a `Poly<_>`.
use std::iter::{Product, Sum}; use std::ops::{Add, Mul};
#[derive(Debug, Clone, Copy, PartialEq, Default)] struct M<T>([T; 2]);
impl<T: Copy + Add<Output = T>> Add for M<T> { type Output = Self; fn add(self, o: Self) -> Self { M([self.0[0] + o.0[0], self.0[1] + o.0[1]]) } }
impl<T: Copy + Add<Output = T> + Default> Sum for M<T> { fn sum<I: Iterator<Item = Self>>(it: I) -> Self { it.fold(M([T::default(); 2]), Add::add) } }
impl<'a, T: Copy + Add<Output = T> + Default + 'a> Sum<&'a M<T>> for M<T> { fn sum<I: Iterator<Item = &'a M<T>>>(it: I) -> Self { it.copied().sum() } }
impl<T: Copy + Mul<Output = T>> Product for M<T> { fn product<I: Iterator<Item = Self>>(it: I) -> Self { it.reduce(|a, b| M([a.0[0] * b.0[0], a.0[1] * b.0[1]])).unwrap() } }
#[derive(Debug, Clone, Copy)] struct Total<T>(T);
impl<T: Sum<T>> Sum<M<T>> for Total<T> { fn sum<I: Iterator<Item = M<T>>>(it: I) -> Self { Total(it.flat_map(|m| m.0).sum()) } }
impl Sum<u8> for Total<u32> { fn sum<I: Iterator<Item = u8>>(it: I) -> Self { Total(it.map(u32::from).sum()) } }
#[derive(Debug)] struct Avg(f64, usize);
impl<'a> Sum<&'a f64> for Avg { fn sum<I: Iterator<Item = &'a f64>>(it: I) -> Self { it.fold(Avg(0.0, 0), |a, x| Avg((a.0 * a.1 as f64 + x) / (a.1 + 1) as f64, a.1 + 1)) } }
fn total<T: Sum<T> + Copy>(v: &[T]) -> T { v.iter().copied().sum() }
fn total_ref<'a, T: 'a + Sum<&'a T>>(v: &'a [T]) -> T { v.iter().sum() }
fn main() {
    let v = [M([1, 2]), M([3, 4])];
    println!("{:?}", v.iter().sum::<M<_>>());
    println!("{:?}", v.iter().copied().sum::<M<_>>());
    println!("{:?}", v.into_iter().product::<M<_>>());
    let x: M<_> = v.iter().map(|m| M([m.0[1], 1])).sum(); println!("{x:?}");
    println!("{:?}", v.into_iter().sum::<Total<_>>());
    println!("{:?}", vec![1u8, 255].into_iter().sum::<Total<_>>());
    println!("{:?}", [1.0, 2.0, 6.0].iter().sum::<Avg>());
    println!("{:?} {:?}", total(&v), total_ref(&v));
    println!("{} {}", total(&[1.5, 2.5]), total_ref(&[1u8, 2]));
    println!("{:?}", v.iter().map(|m| Some(*m)).sum::<Option<M<_>>>());
    println!("{:?}", v.iter().map(|m| if m.0[0] > 1 { Err("big") } else { Ok(*m) }).product::<Result<M<_>, _>>());
    println!("{:?}", std::iter::empty::<M<u8>>().sum::<M<_>>());
    let by: Vec<M<i32>> = v.chunks(1).map(|c| c.iter().sum()).collect(); println!("{by:?}");
}
