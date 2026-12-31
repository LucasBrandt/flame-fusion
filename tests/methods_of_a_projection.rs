// What an associated type with parameters leads to has its own methods, however it was come by.
trait Select { type Rotator<const N: u32>: Default; type Plain: Default; }
struct Normal;
impl Select for Normal { type Rotator<const N: u32> = Rot<N>; type Plain = Rot<1>; }
#[derive(Default)]
struct Rot<const N: u32> { next: u32 }
impl<const N: u32> Rot<N> { fn skip(&mut self) -> u32 { self.next += 1; self.next * N } }
fn it() -> impl Default + Iterator<Item = u8> { std::iter::empty::<u8>() }
fn main() {
    let mut r = <Normal as Select>::Rotator::<{ 0 + 1 + 1 }>::default();
    println!("{} {}", r.skip(), r.skip());
    let mut r = <Normal as Select>::Plain::default();
    println!("{} {} {}", r.skip(), r.skip(), it().count());
    errors();
}
trait Parse {
    type Error;
    fn parse(&self) -> Result<u8, Self::Error>;
}
struct Wrong(u8);
impl Wrong {
    fn cloned(self) -> Vec<u8> {
        vec![self.0; 2]
    }
}
struct Digit(char);
impl Parse for Digit {
    type Error = Wrong;
    fn parse(&self) -> Result<u8, Wrong> {
        if self.0.is_ascii_digit() { Ok(self.0 as u8 - b'0') } else { Err(Wrong(7)) }
    }
}
fn all(p: impl Parse<Error = Wrong>) -> impl Parse<Error = Wrong> {
    p
}
fn errors() {
    println!("{:?} {:?}", all(Digit('4')).parse().map_err(|e| e.cloned()), all(Digit('x')).parse().map_err(|e| e.cloned()));
}
