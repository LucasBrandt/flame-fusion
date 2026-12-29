trait Pe<I> { fn mk(i: I) -> Self; } impl<I> Pe<I> for (I, u8) { fn mk(i: I) -> Self { (i, 1) } } impl<I> Pe<I> for () { fn mk(_: I) {} }
trait P<I> { type Out; type Error; fn go(&mut self, i: I) -> Result<(I, Self::Out), Self::Error>; }
impl<I, O, E: Pe<I>, F: FnMut(I) -> Result<(I, O), E>> P<I> for F { type Out = O; type Error = E; fn go(&mut self, i: I) -> Result<(I, O), E> { self(i) } }
macro_rules! tup { ($($a:ident $b:ident $x:ident)+) => { impl<I, E: Pe<I>, $($a, $b),+> P<I> for ($($b),+,) where I: Clone, $($b: P<I, Out = $a, Error = E>),+ { type Out = ($($a),+,); type Error = E; fn go(&mut self, i: I) -> Result<(I, Self::Out), E> { #[allow(non_snake_case)] let ($(ref mut $b),+,) = *self; $(let (i, $x) = $b.go(i)?;)+ Ok((i, ($($x),+,))) } } } }
tup!(A FA a B FB b); tup!(A FA a B FB b C FC c);
trait N: Sized { fn first(self) -> Option<(Self, u8)>; } impl N for &[u8] { fn first(self) -> Option<(Self, u8)> { self.split_first().map(|(a, b)| (b, *a)) } }
fn one<I: N + Clone, E: Pe<I>>(i: I) -> Result<(I, u8), E> { i.clone().first().ok_or_else(|| E::mk(i)) }
fn two<I: N + Clone, E: Pe<I>>(i: I) -> Result<(I, u16), E> { (one, one).go(i).map(|(i, (a, b))| (i, (a as u16) * 256 + b as u16)) }
fn main() { more();
    let d = [1u8, 2, 3, 4]; let r: Result<_, (&[u8], u8)> = (one, two).go(&d[..]); println!("{:?}", r);
    let r: Result<_, ()> = (two, one, two).go(&d[..]); println!("{:?}", r); show("x", (two, two).go(&d[1..]));
}
fn show<O: std::fmt::Debug>(l: &str, r: Result<(&[u8], O), (&[u8], u8)>) { println!("{l} {r:?}"); }
trait Q<I>: P<I> { fn run(&mut self, i: I) -> Result<(I, Self::Out), Self::Error> { self.go(i) } } impl<I, T: P<I>> Q<I> for T {}
pub fn more() { let d = [1u8, 2, 3, 4, 5]; show("run", (one, two).run(&d[..])); show("one", (one, one, one).run(&d[1..])); }
