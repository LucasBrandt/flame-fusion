use std::fmt::Debug;
trait Shape { fn area(&self) -> f64; fn name(&self) -> String { format!("shape {}", self.area()) } fn scale<T: Into<f64>>(&self, k: T) -> f64 { self.area() * k.into() } }
#[derive(Clone, Debug)] struct Sq(f64); struct Ci { r: f64 }
impl Shape for Sq { fn area(&self) -> f64 { self.0 * self.0 } } impl Shape for Ci { fn area(&self) -> f64 { 3.0 * self.r * self.r } fn name(&self) -> String { "circle".into() } }
impl Sq { fn name(&self) -> String { "inherent".into() } }
fn sq(x: f64) -> impl Shape { Sq(x) }
fn two(x: f64) -> (impl Shape, impl Shape + Clone + Debug) { (Ci { r: x }, Sq(x)) }
fn maybe(b: bool) -> Option<impl Shape> { if b { Some(Ci { r: 1.0 }) } else { None } }
fn pass<S: Shape>(s: S) -> impl Shape { s }
trait P<I> { type Out; type Err; fn go(&mut self, i: I) -> Result<(I, Self::Out), Self::Err>; fn map<F, O2>(self, f: F) -> Map<Self, F> where Self: Sized, F: FnMut(Self::Out) -> O2 { Map { p: self, f } } fn run<M: Mode>(&mut self, i: I) -> Result<(I, M::Of<Self::Out>), Self::Err> { self.go(i).map(|(i, o)| (i, M::make(o))) } }
trait Mode { type Of<T>; fn make<T>(t: T) -> Self::Of<T>; } struct Emit; impl Mode for Emit { type Of<T> = T; fn make<T>(t: T) -> T { t } } struct Skip; impl Mode for Skip { type Of<T> = (); fn make<T>(_: T) {} }
struct Map<A, F> { p: A, f: F } impl<I, A: P<I>, F: FnMut(A::Out) -> O2, O2> P<I> for Map<A, F> { type Out = O2; type Err = A::Err; fn go(&mut self, i: I) -> Result<(I, O2), A::Err> { let (i, o) = self.p.go(i)?; Ok((i, (self.f)(o))) } }
impl<I, O, E, F: FnMut(I) -> Result<(I, O), E>> P<I> for F { type Out = O; type Err = E; fn go(&mut self, i: I) -> Result<(I, O), E> { self(i) } }
struct Tag<T, E> { t: T, e: std::marker::PhantomData<E> }
impl<'a, E: From<&'a str>> P<&'a str> for Tag<&'static str, E> { type Out = &'a str; type Err = E; fn go(&mut self, i: &'a str) -> Result<(&'a str, &'a str), E> { if i.starts_with(self.t) { Ok((&i[self.t.len()..], &i[..self.t.len()])) } else { Err(E::from(i)) } } }
struct Both<A, B>(A, B); impl<I, A: P<I>, B: P<I, Err = A::Err>> P<I> for Both<A, B> { type Out = (A::Out, B::Out); type Err = A::Err; fn go(&mut self, i: I) -> Result<(I, Self::Out), A::Err> { let (i, a) = self.0.go(i)?; let (i, b) = self.1.go(i)?; Ok((i, (a, b))) } }
fn tag<'a, E: From<&'a str>>(t: &'static str) -> impl P<&'a str, Out = &'a str, Err = E> { Tag { t, e: std::marker::PhantomData } }
fn both<I, O1, O2, E, A: P<I, Out = O1, Err = E>, B: P<I, Out = O2, Err = E>>(a: A, b: B) -> impl P<I, Out = (O1, O2), Err = E> { Both(a, b) }
fn first<I, O1, O2, E, A: P<I, Out = O1, Err = E>, B: P<I, Out = O2, Err = E>>(a: A, b: B) -> impl P<I, Out = O1, Err = E> { both(a, b).map(|(a, _)| a) }
fn digit(i: &str) -> Result<(&str, u32), String> { match i.chars().next().and_then(|c| c.to_digit(10)) { Some(d) => Ok((&i[1..], d)), None => Err(format!("no digit at {i:?}")) } }
fn main() {
    let s = sq(2.0); println!("{} {} {}", s.area(), s.name(), s.scale(2u8));
    let (a, b) = two(3.0); println!("{} {} {:?} {}", a.name(), b.clone().name(), b, b.scale(0.5f32));
    println!("{:?} {}", maybe(true).map(|m| m.area()), maybe(false).is_none());
    let p = pass(Ci { r: 2.0 }); let d: Box<dyn Dy> = Box::new(p); println!("{}", d.dy());
    let r: Result<_, String> = both(tag("ab"), digit).go("ab7x"); println!("{:?}", r);
    let mut q = first(both(tag("("), digit), tag(")")).map(|(a, n)| format!("{a}{}", n + 1)); let r: Result<_, String> = q.go("(5)rest"); println!("{:?} {:?}", r, q.go("(x"));
    println!("{:?}", both(digit, digit).run::<Emit>("12")); println!("{:?}", both(digit, digit).run::<Skip>("1"));
}
trait Dy { fn dy(&self) -> String; } impl<T: Shape> Dy for T { fn dy(&self) -> String { format!("dy {}", self.name()) } }
