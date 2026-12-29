use std::ops::{Add, Sub};
trait Multiple<U, Output> { const VALUE: Output; type Output; }
#[derive(Clone, Copy)] struct Minute; #[derive(Clone, Copy)] struct Second;
impl Multiple<Second, i64> for Minute { const VALUE: i64 = 60; type Output = i64; }
impl Multiple<Second, u8> for Minute { const VALUE: u8 = 61; type Output = u8; }
const fn value<T, U, Output>(_: T) -> Output where T: Multiple<U, Output> + Copy { T::VALUE }
impl Minute { fn per<U, O>(self, _u: U) -> O where Self: Multiple<U, O> + Copy { value::<Self, U, O>(self) } }
trait Timelike: Sized { fn ns(&self) -> u32; fn with(&self, n: u32) -> Self; }
#[derive(Debug, Clone, Copy, PartialEq)] struct Delta(i64);
#[derive(Debug, Clone, Copy, PartialEq)] struct DT<T>(u32, T);
trait Round { fn round(self, d: u16) -> Self; }
impl<T> Round for T where T: Timelike + Add<Delta, Output = T> + Sub<Delta, Output = T> { fn round(self, d: u16) -> T { let k = self.ns() % d as u32; if k * 2 >= d as u32 { self + Delta((d as u32 - k) as i64) } else { self - Delta(k as i64) } } }
impl<Z: Clone> Timelike for DT<Z> { fn ns(&self) -> u32 { self.0 } fn with(&self, n: u32) -> Self { DT(n, self.1.clone()) } }
impl<Z> Add<Delta> for DT<Z> { type Output = DT<Z>; fn add(self, r: Delta) -> DT<Z> { DT((self.0 as i64 + r.0) as u32, self.1) } }
impl<Z> Add<std::time::Duration> for DT<Z> { type Output = DT<Z>; fn add(self, r: std::time::Duration) -> DT<Z> { DT(self.0 + r.as_nanos() as u32, self.1) } }
impl<Z> Sub<Delta> for DT<Z> { type Output = DT<Z>; fn sub(self, r: Delta) -> DT<Z> { DT((self.0 as i64 - r.0) as u32, self.1) } }
impl<Z> Sub<DT<Z>> for DT<Z> { type Output = Delta; fn sub(self, r: DT<Z>) -> Delta { Delta(self.0 as i64 - r.0 as i64) } }
impl<Z> Sub<&DT<Z>> for DT<Z> { type Output = Delta; fn sub(self, r: &DT<Z>) -> Delta { Delta(self.0 as i64 - r.0 as i64) } }
#[derive(Clone, Copy, Debug)] struct Flags(u8);
const A: Flags = Flags(0o15);
const TABLE: &[Flags; 3] = &[A, Flags(2), A];
impl Flags { const fn from(y: i32) -> Flags { TABLE[y as usize] } }
struct Mdf(u32); impl Mdf { const fn new(m: u32, Flags(f): Flags) -> Option<Mdf> { if m > 12 { None } else { Some(Mdf(m << 4 | f as u32)) } } const fn flags(&self) -> Flags { Flags((self.0 & 0xf) as u8) } }
struct Date { yof: std::num::NonZeroI32 }
impl Date { fn flags(&self) -> Flags { Flags((self.yof.get() & 0xf) as u8) } fn new(y: i32) -> Date { let mdf = match Mdf::new(3, Flags::from(y)) { Some(m) => m, None => panic!() }; Date { yof: std::num::NonZeroI32::new((y << 8) | mdf.flags().0 as i32).unwrap() } } }
fn main() {
    println!("{} {}", Minute.per::<_, i64>(Second), value::<_, Second, u8>(Minute));
    println!("{:?} {:?}", DT(1234, 'z').round(100), DT(1250, 'z').round(100));
    println!("{:?}", DT(5, ()) - DT(3, ()));
    println!("{:?}", Date::new(0).flags());
}
