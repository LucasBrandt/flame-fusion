// Everything is `TryInto` itself, and what a TryFrom makes of it: which `Count<M>` or `Signed<M>` a `Count<8>` is taken for, if nothing else says it.
#[derive(Copy, Clone, Debug)]
pub struct Count<const MAX: u32> { bits: u32 }
#[derive(Copy, Clone, Debug)]
pub struct Checked<C, T> { count: C, value: T }
pub type CheckedU<const MAX: u32, T> = Checked<Count<MAX>, T>;
impl<C, T> Checked<C, T> { fn into(self) -> (C, T) { (self.count, self.value) } }
impl<const MAX: u32, U: Into<u64> + Copy> CheckedU<MAX, U> {
    pub fn new(count: impl TryInto<Count<MAX>>, value: U) -> Result<Self, String> {
        let count @ Count { bits } = count.try_into().map_err(|_| "conv".to_string())?;
        if bits > MAX || value.into() >> bits != 0 { return Err(format!("{} bits of {}", bits, MAX)); }
        Ok(Self { count, value })
    }
}
impl<const MAX: u32> TryFrom<u32> for Count<MAX> { type Error = u32; fn try_from(n: u32) -> Result<Self, u32> { if n <= MAX { Ok(Count { bits: n }) } else { Err(n) } } }
fn w<const MAX: u32, U: Into<u64> + Copy + std::fmt::Debug>(c: Count<MAX>, v: U) -> Result<(), String> {
    let (c, v) = Checked::<Count<MAX>, U>::new(c, v)?.into();
    println!("{:?} {:?} {}", c, v, MAX);
    let (c, v) = CheckedU::new(c, v)?.into();
    println!("{:?} {:?} {}", c, v, MAX);
    let (c, v) = CheckedU::<MAX, _>::new(3, v)?.into();
    println!("{:?} {:?} {}", c, v, MAX);
    Ok(())
}
fn a<const M: u32>(c: impl Into<Count<M>>) -> u32 { c.into().bits + M }
fn b<const M: u32>(c: impl TryInto<Count<M>>) -> u32 { c.try_into().map_or(0, |c| c.bits + M) }
#[derive(Copy, Clone, Debug)]
pub struct Signed<const MAX: u32> { bits: u32 }
impl<const MAX: u32> TryFrom<Count<MAX>> for Signed<MAX> { type Error = (); fn try_from(c: Count<MAX>) -> Result<Self, ()> { c.bits.checked_sub(1).map(|bits| Signed { bits }).ok_or(()) } }
impl<const MAX: u32> TryFrom<u32> for Signed<MAX> { type Error = u32; fn try_from(n: u32) -> Result<Self, u32> { n.checked_sub(1).map(|bits| Signed { bits }).ok_or(n) } }
struct Fixed<const N: u32>;
impl<const N: u32> From<Fixed<N>> for Signed<N> { fn from(_: Fixed<N>) -> Self { Signed { bits: N * 2 } } }
fn s<const M: u32>(c: impl TryInto<Signed<M>>) -> Option<(Signed<M>, u32)> { c.try_into().ok().map(|c| (c, M)) }
fn main() {
    println!("{:?} {:?} {:?} {:?}", s(Count::<8> { bits: 4 }), s(Count::<9> { bits: 0 }), s(Fixed::<7>), s::<5>(3));
    println!("{} {} {} {}", a(Count::<8> { bits: 4 }), b(Count::<8> { bits: 4 }), b::<3>(2), b::<3>(4));
    println!("{:?}", w(Count::<8> { bits: 4 }, 7u8));
    println!("{:?}", w(Count::<2> { bits: 2 }, 3u16));
    println!("{:?}", w(Count::<{ u32::MAX }> { bits: 20 }, 300u16));
}
