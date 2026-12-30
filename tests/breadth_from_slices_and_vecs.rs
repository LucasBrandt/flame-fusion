trait Enc<T: ?Sized> { fn n(&self) -> usize; } impl Enc<str> for &str { fn n(&self) -> usize { self.len() } } impl<T, E: Enc<T> + ?Sized> Enc<T> for &E where T: ?Sized { fn n(&self) -> usize { (**self).n() } }
struct Z<'a, T: ?Sized>(usize, &'a [u8], std::marker::PhantomData<Box<T>>);
impl<A: Enc<T>, T: ?Sized> From<&Vec<A>> for Z<'static, T> { fn from(e: &Vec<A>) -> Self { Self::from(e.as_slice()) } }
impl<A: Enc<T>, T: ?Sized> From<&[A]> for Z<'static, T> { fn from(e: &[A]) -> Self { Z(e.iter().map(|x| x.n()).sum(), &[], std::marker::PhantomData) } }
impl<A: Enc<T>, T: ?Sized, const N: usize> From<&[A; N]> for Z<'static, T> { fn from(e: &[A; N]) -> Self { Self::from(e.as_slice()) } }
fn main() { println!("{} {}", Z::<str>::from(&["a", "bcd", ""]).0, Z::<str>::from(&vec!["xy"]).0); let z: Z<str> = (&["q"][..]).into(); println!("{}", z.0); }
