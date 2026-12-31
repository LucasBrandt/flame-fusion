use std::convert::TryInto;
trait Mine {
    fn to<T>(self) -> Result<T, Self::Error> where Self: TryInto<T>, Self: Sized { std::convert::TryInto::try_into(self) }
}
impl<T> Mine for T where T: From<u8> {}
trait Same {
    fn try_into<T>(self) -> Result<T, Self::Error> where Self: TryInto<T>, Self: Sized { std::convert::TryInto::try_into(self) }
}
impl<T> Same for T where T: From<u8> {}
fn plain<A: TryInto<B>, B>(a: A) -> Option<B> { a.try_into().ok() }
fn main() {
    println!("{:?}", plain::<u64, u8>(300));
    println!("{:?} {:?}", 300u64.to::<u8>().is_err(), 200u64.to::<u8>());
    let x = 300u64;
    println!("{:?} {:?}", Same::try_into::<u8>(x).is_err(), Same::try_into::<u8>(200u64));
}
