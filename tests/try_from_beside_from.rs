// A type with a From for one type and a TryFrom for another: the From makes a TryFrom as well.
#[derive(Debug)] struct Signed { bits: u32 }
struct Fixed; struct Count { bits: u32 }
impl TryFrom<Count> for Signed { type Error = (); fn try_from(c: Count) -> Result<Self, ()> { c.bits.checked_sub(1).map(|bits| Signed { bits }).ok_or(()) } }
impl From<Fixed> for Signed { fn from(_: Fixed) -> Self { Signed { bits: 2 } } }
fn s(c: impl TryInto<Signed>) -> Option<Signed> { c.try_into().ok() }
fn main() {
    let a: Result<Signed, _> = Fixed.try_into(); println!("{:?}", a);
    println!("{:?}", s(Fixed));
    println!("{:?}", s(Count { bits: 3 }));
    println!("{:?}", Signed::try_from(Fixed));
    1u8.more();
}
struct Own(u32); impl Into<Signed> for Own { fn into(self) -> Signed { Signed { bits: self.0 } } }
trait More { fn more(&self); }
impl More for u8 { fn more(&self) {
    println!("{:?} {:?} {:?}", s(Own(5)), Signed::try_from(Own(6)), Signed::try_from(Count { bits: 0 }));
    println!("{:?}", <Signed as TryFrom<Fixed>>::try_from(Fixed));
    println!("{:?}", Some(Fixed).map(Signed::try_from));
    println!("{:?}", Some(Count { bits: 9 }).map(Signed::try_from));
    println!("{:?}", Signed::try_from(Signed { bits: 1 }));
    let r: Result<Signed, std::convert::Infallible> = Signed::try_from(Fixed); println!("{:?}", r);
} }
