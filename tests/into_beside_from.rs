// A type with an Into of its own to something that also has a From.
#[derive(Debug, PartialEq)] struct Signed { bits: u32 }
struct Fixed; struct Own(u32); struct Two(u8);
impl From<Fixed> for Signed { fn from(_: Fixed) -> Self { Signed { bits: 2 } } }
impl Into<Signed> for Own { fn into(self) -> Signed { Signed { bits: self.0 } } }
impl Into<Signed> for Two { fn into(self) -> Signed { Signed { bits: 100 } } }
impl Into<String> for Two { fn into(self) -> String { format!("two {}", self.0) } }
impl Into<u64> for Two { fn into(self) -> u64 { 64 } }
impl Into<Signed> for &Two { fn into(self) -> Signed { Signed { bits: 200 } } }
fn a(x: impl Into<Signed>) -> Signed { x.into() }
fn t<X, E: std::fmt::Debug>(x: impl TryInto<X, Error = E>) -> X { x.try_into().unwrap() }
fn main() {
    let x: Signed = Own(5).into(); println!("{:?} {:?} {:?} {:?} {:?}", x, a(Own(6)), a(Fixed), a(Two(1)), a(&Two(1)));
    println!("{:?} {:?} {:?} {:?} {:?}", t::<Signed, _>(Own(7)), t::<Signed, _>(Two(7)), t::<String, _>(Two(8)), t::<u64, _>(Two(9)), t::<Signed, _>(&Two(9)));
    println!("{:?}", [Own(1), Own(2)].map(Into::<Signed>::into));
    println!("{:?}", [Own(1), Own(2)].map(<Own as Into<Signed>>::into));
    let y: Result<String, _> = Two(3).try_into(); let y: Result<String, std::convert::Infallible> = y; println!("{:?}", y);
    println!("{:?} {:?}", String::try_from(Two(3)), u64::try_from(Two(3)));
    println!("{:?}", 300u64.try_into().map(|x: u8| x).map_err(|e: std::num::TryFromIntError| e.to_string()));
    println!("{:?}", Some(300u64).map(u8::try_from).unwrap().map_err(|e| e.to_string()));
}
