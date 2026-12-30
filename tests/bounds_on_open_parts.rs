// Bounds about what belongs to a parameter that is still open: for<'s> Info<'s, I::Token, I::Range>.
use std::marker::PhantomData;
pub trait Source { type Token: Clone + PartialEq; type Range: Clone; fn next(&mut self) -> Option<Self::Token>; }
impl<'a> Source for &'a [u8] { type Token = u8; type Range = &'a [u8]; fn next(&mut self) -> Option<u8> { let (a, b) = self.split_first()?; *self = b; Some(*a) } }
pub trait Info<'s, T, R> { fn say(&'s self) -> String; }
pub struct Range<R>(pub R);
impl<'s, T, R: Clone> Info<'s, T, R> for Range<R> { fn say(&'s self) -> String { "range".to_string() } }
impl<'s, T, R> Info<'s, T, R> for &'static str { fn say(&'s self) -> String { self.to_string() } }
pub trait Parser<I: Source> {
    type Output;
    fn parse(&mut self, input: &mut I) -> Option<Self::Output>;
    fn hint(&mut self, out: &mut Vec<String>) { let _ = out; }
    fn map<F, B>(self, f: F) -> Map<Self, F> where Self: Sized, F: FnMut(Self::Output) -> B { Map(self, f) }
    fn expected<S>(self, s: S) -> Expected<Self, S> where Self: Sized, S: for<'s> Info<'s, I::Token, I::Range> { Expected(self, s) }
}
pub struct Map<P, F>(P, F);
impl<I: Source, A, B, P: Parser<I, Output = A>, F: FnMut(A) -> B> Parser<I> for Map<P, F> {
    type Output = B;
    fn parse(&mut self, input: &mut I) -> Option<B> { let a = self.0.parse(input)?; Some((self.1)(a)) }
    fn hint(&mut self, out: &mut Vec<String>) { self.0.hint(out) }
}
pub struct Expected<P, S>(P, S);
impl<I: Source, P: Parser<I>, S> Parser<I> for Expected<P, S> where S: for<'s> Info<'s, I::Token, I::Range> {
    type Output = P::Output;
    fn parse(&mut self, input: &mut I) -> Option<P::Output> { self.0.parse(input) }
    fn hint(&mut self, out: &mut Vec<String>) { out.push(self.1.say()) }
}
pub struct Tokens<C, T, I> { cmp: C, tokens: T, _m: PhantomData<I> }
impl<I, C, T> Parser<I> for Tokens<C, T, I> where C: FnMut(T::Item, I::Token) -> bool, T: Clone + IntoIterator, I: Source {
    type Output = T;
    fn parse(&mut self, input: &mut I) -> Option<T> {
        for t in self.tokens.clone() { let n = input.next()?; if !(self.cmp)(t, n) { return None; } }
        Some(self.tokens.clone())
    }
}
pub fn tokens<C, T, I>(tokens: T, cmp: C) -> Tokens<C, T, I> where C: FnMut(T::Item, I::Token) -> bool, T: Clone + IntoIterator, I: Source { Tokens { cmp, tokens, _m: PhantomData } }

pub struct Bytes<C, I>(&'static [u8], C, PhantomData<I>);
impl<'b, C, I> Parser<I> for Bytes<C, I> where C: FnMut(u8, u8) -> bool, I: Source<Token = u8, Range = &'b [u8]> {
    type Output = &'static [u8];
    fn parse(&mut self, input: &mut I) -> Option<Self::Output> {
        let Bytes(ref mut s, ref mut cmp, _) = *self;
        let s = *s;
        let mut p = tokens(s.iter().cloned(), cmp).map(move |_| s).expected(Range(s));
        { let _: &mut dyn Parser<I, Output = &'static [u8]> = &mut p; }
        p.parse(input)
    }
    fn hint(&mut self, out: &mut Vec<String>) {
        let Bytes(ref mut s, ref mut cmp, _) = *self;
        let s = *s;
        let mut p = tokens(s.iter().cloned(), cmp).map(move |_| s).expected(Range(s));
        { let _: &mut dyn Parser<I, Output = &'static [u8]> = &mut p; }
        p.hint(out)
    }
}
fn bytes<C: FnMut(u8, u8) -> bool, I>(s: &'static [u8], c: C) -> Bytes<C, I> { Bytes(s, c, PhantomData) }
fn main() {
    let mut p = bytes(b"abc", |l: u8, r: u8| l == r.to_ascii_lowercase()).map(|x: &'static [u8]| x.len());
    let mut i = &b"aBcd"[..];
    println!("{:?} {:?}", p.parse(&mut i), i);
    let mut o = Vec::new();
    p.hint(&mut o);
    println!("{:?}", o);
}
