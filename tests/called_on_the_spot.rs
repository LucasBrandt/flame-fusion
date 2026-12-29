// The result of a method that returns an `impl Parser`, called on the spot.
type R<'a, T> = Result<(T, &'a str), &'a str>;
trait P<'a, T>: Fn(&'a str) -> R<'a, T> { fn map<U>(self, f: impl Fn(T) -> U) -> impl P<'a, U> where Self: Sized { move |s| self(s).map(|(t, r)| (f(t), r)) } fn or(self, o: impl P<'a, T>) -> impl P<'a, T> where Self: Sized { move |s| self(s).or_else(|_| o(s)) } fn then<U>(self, o: impl P<'a, U>) -> impl P<'a, (T, U)> where Self: Sized { move |s| { let (a, s) = self(s)?; let (b, s) = o(s)?; Ok(((a, b), s)) } } }
impl<'a, T, F: Fn(&'a str) -> R<'a, T>> P<'a, T> for F {}
fn tag<'a>(t: &'static str) -> impl P<'a, &'a str> + Copy { move |s: &'a str| s.strip_prefix(t).map(|r| (t, r)).ok_or(s) }
fn dig<'a>(s: &'a str) -> R<'a, i32> { s[..1].parse().map(|n| (n, &s[1..])).map_err(|_| s) }
fn main() { println!("{:?}", tag("a").map(|x| x.len())("ab")); }
