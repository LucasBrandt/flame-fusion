trait Pe<I>: Sized { fn mk(i: I, k: char) -> Self; fn app(_: I, o: Self) -> Self { o } } impl<I> Pe<I> for (I, char) { fn mk(i: I, k: char) -> Self { (i, k) } }
trait P<I> { type Out; type Error; fn go(&mut self, i: I) -> Result<(I, Self::Out), Self::Error>; fn parse(&mut self, i: I) -> Result<(I, Self::Out), Self::Error> { self.go(i) } fn and<O2, G: P<I, Out = O2, Error = Self::Error>>(self, g: G) -> And<Self, G> where Self: Sized { And { f: self, g } } }
impl<I, O, E: Pe<I>, F: FnMut(I) -> Result<(I, O), E>> P<I> for F { type Out = O; type Error = E; fn go(&mut self, i: I) -> Result<(I, O), E> { self(i) } }
struct And<F, G> { f: F, g: G } impl<I, E: Pe<I>, F: P<I, Error = E>, G: P<I, Error = E>> P<I> for And<F, G> { type Out = (F::Out, G::Out); type Error = E; fn go(&mut self, i: I) -> Result<(I, Self::Out), E> { let (i, a) = self.f.go(i)?; let (i, b) = self.g.go(i)?; Ok((i, (a, b))) } }
struct Choice<T>(T); fn alt<L>(l: L) -> Choice<L> { Choice(l) }
impl<I: Clone, O, E: Pe<I>, A: P<I, Out = O, Error = E>, B: P<I, Out = O, Error = E>> P<I> for Choice<(A, B)> { type Out = O; type Error = E; fn go(&mut self, i: I) -> Result<(I, O), E> { match self.0.0.go(i.clone()) { Err(_) => self.0.1.go(i.clone()).map_err(|e| E::app(i, e)), r => r } } }
struct Fail<O, E>(std::marker::PhantomData<(O, E)>); impl<I, O, E: Pe<I>> P<I> for Fail<O, E> { type Out = O; type Error = E; fn go(&mut self, i: I) -> Result<(I, O), E> { Err(E::mk(i, 'F')) } }
fn fail<I, O, E: Pe<I>>() -> impl P<I, Out = O, Error = E> { Fail(std::marker::PhantomData) }
struct Map<F, G, O> { f: F, g: G, o: std::marker::PhantomData<O> } impl<I, O, O2, E: Pe<I>, F: P<I, Out = O, Error = E>, G: FnMut(O) -> O2> P<I> for Map<F, G, O2> { type Out = O2; type Error = E; fn go(&mut self, i: I) -> Result<(I, O2), E> { let (i, o) = self.f.go(i)?; Ok((i, (self.g)(o))) } }
fn tag<'a, E: Pe<&'a str>>(t: &'static str) -> impl Fn(&'a str) -> Result<(&'a str, &'a str), E> { move |i| if let Some(r) = i.strip_prefix(t) { Ok((r, &i[..t.len()])) } else { Err(E::mk(i, 'T')) } }
fn cut<I, E: Pe<I>, F: P<I, Error = E>>(f: F) -> impl P<I, Out = <F as P<I>>::Out, Error = E> { f }
fn map<I, O2, E: Pe<I>, F: P<I, Error = E>, G: FnMut(F::Out) -> O2>(f: F, g: G) -> impl P<I, Out = O2, Error = E> { Map { f, g, o: std::marker::PhantomData } }
fn fold<I: Clone, E: Pe<I>, F: P<I, Error = E>, G: FnMut(R, F::Out) -> R, H: FnMut() -> R, R>(mut f: F, mut h: H, mut g: G) -> impl FnMut(I) -> Result<(I, R), E> { move |mut i: I| { let mut r = h(); loop { match f.go(i.clone()) { Ok((j, o)) => { i = j; r = g(r, o); } Err(_) => return Ok((i, r)) } } } }
type R<'a, T> = Result<(&'a str, T), (&'a str, char)>;
fn num(i: &str) -> R<'_, i64> { let n = i.bytes().take_while(|b| b.is_ascii_digit()).count(); if n == 0 { Err((i, 'N')) } else { Ok((&i[n..], i[..n].parse().unwrap())) } }
fn sum<'a>(mut next: impl FnMut(&'a str) -> R<'a, i64>) -> impl FnMut(&'a str) -> R<'a, i64> { move |i| { let (i, first) = next(i)?; fold(alt((tag("+"), tag("-"))).and(cut(&mut next)), move || first.clone(), |a, (op, b)| if op == "+" { a.wrapping_add(b) } else { a - b }).parse(i) } }
fn main() {
    let r: R<_> = alt((tag("one"), fail())).parse("two"); println!("{:?}", r);
    let r: R<_> = alt((fail(), tag("one"))).parse("one"); println!("{:?}", r);
    println!("{:?}", sum(num)("1+2-10+4;"));
    println!("{:?}", map(alt((map(tag("x"), |s| s.len()), cut(map(num, |n| n as usize)))), |n| n * 2).parse("21!") as R<usize>);
}
