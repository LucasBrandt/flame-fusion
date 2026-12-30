fn d(x: impl AsRef<[u8]>) -> usize { size_of_val(&x) + x.as_ref().len() } fn e<A: AsRef<[u8]>>(_: A) -> &'static str { std::any::type_name::<A>() }
trait Parser<I> { type Out; type Error; fn go(&mut self, i: I) -> Result<(I, Self::Out), Self::Error>; }
impl<I, O, E, F: FnMut(I) -> Result<(I, O), E>> Parser<I> for F { type Out = O; type Error = E; fn go(&mut self, i: I) -> Result<(I, O), E> { self(i) } }
struct It<I, E, F> { i: I, f: F, e: Option<E> }
fn iterator<I, E, F: Parser<I, Error = E>>(i: I, f: F) -> It<I, E, F> { println!("{}", size_of::<E>()); It { i, f, e: None } }
impl<I: Clone, O, E, F: Parser<I, Out = O, Error = E>> Iterator for &mut It<I, E, F> { type Item = O; fn next(&mut self) -> Option<O> { match self.f.go(self.i.clone()) { Ok((i, o)) => { self.i = i; Some(o) } Err(e) => { self.e = Some(e); None } } } }
fn num(s: &str) -> Result<(&str, u32), (String, u64)> { let n = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len()); s[..n].parse().map(|x| (s[n..].trim_start(), x)).map_err(|_| (s.to_string(), 7)) }
struct Pair<A, B>(A, B); impl<I, A: Parser<I>, B: Parser<I, Error = A::Error>> Parser<I> for Pair<A, B> { type Out = (A::Out, B::Out); type Error = A::Error; fn go(&mut self, i: I) -> Result<(I, Self::Out), A::Error> { let (i, a) = self.0.go(i)?; let (i, b) = self.1.go(i)?; Ok((i, (a, b))) } }
fn pair<I, E, A: Parser<I, Error = E>, B: Parser<I, Error = E>>(a: A, b: B) -> impl Parser<I, Out = (A::Out, B::Out), Error = E> { Pair(a, b) }
fn main() { println!("{} {} {}", d(b""), d([]), d([1, 2])); println!("{} {}", e([]), e(&[1][..])); let mut it = iterator("1 2 3 x", num); println!("{:?} {:?}", (&mut it).collect::<Vec<_>>(), it.e); let mut it = iterator("1 2 3 x", pair(num, num)); println!("{:?} {:?}", (&mut it).collect::<Vec<_>>(), it.e); }
