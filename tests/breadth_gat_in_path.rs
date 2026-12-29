trait Select { type Rot<const N: u32>: Default + Step; type Li<T>; }
trait Step { fn step(&self) -> u32; }
#[derive(Default)] struct R<const N: u32>(u32); impl<const N: u32> Step for R<N> { fn step(&self) -> u32 { N + self.0 } }
#[derive(Default)] struct B; impl Step for B { fn step(&self) -> u32 { 0 } }
struct Fair; impl Select for Fair { type Rot<const N: u32> = R<N>; type Li<T> = Vec<T>; }
struct Biased; impl Select for Biased { type Rot<const N: u32> = B; type Li<T> = Option<T>; }
macro_rules! go { ($t:ty, $($n:tt)*) => {{ let r = <$t as Select>::Rot::<{ $($n)* }>::default(); r.step() }} }
fn main() { println!("{} {}", go!(Fair, 1 + 2), go!(Biased, 1)); let v = <Fair as Select>::Li::<u8>::with_capacity(4); println!("{:?} {}", v, <Vec<u8> as IntoIterator>::into_iter(vec![1]).len()); println!("{}", <str as ToString>::to_string("x")); }
