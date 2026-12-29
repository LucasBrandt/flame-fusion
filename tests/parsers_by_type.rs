// Parser combinators as nom has them, where most types are only known from the outside.
use std::collections::BTreeMap;

type Res<I, O> = Result<(I, O), String>;

trait Parser<I, O> {
    fn parse(&mut self, input: I) -> Res<I, O>;
}
impl<I, O, F: FnMut(I) -> Res<I, O>> Parser<I, O> for F {
    fn parse(&mut self, input: I) -> Res<I, O> {
        self(input)
    }
}
trait Input: Clone {
    fn len_(&self) -> usize;
    fn cut(&self, at: usize) -> (Self, Self);
}
impl<'a> Input for &'a [u8] {
    fn len_(&self) -> usize {
        self.len()
    }
    fn cut(&self, at: usize) -> (Self, Self) {
        (&self[at..], &self[..at])
    }
}
impl<'a> Input for &'a str {
    fn len_(&self) -> usize {
        self.len()
    }
    fn cut(&self, at: usize) -> (Self, Self) {
        (&self[at..], &self[..at])
    }
}
fn take<I: Input>(n: usize) -> impl FnMut(I) -> Res<I, I> {
    move |i: I| if i.len_() < n { Err(format!("{} more", n - i.len_())) } else { Ok(i.cut(n)) }
}
fn map<I, A, B>(mut p: impl Parser<I, A>, f: impl Fn(A) -> B) -> impl FnMut(I) -> Res<I, B> {
    move |i| p.parse(i).map(|(rest, a)| (rest, f(a)))
}
fn list<I: Input, O>(mut p: impl Parser<I, O>) -> impl FnMut(I) -> Res<I, Vec<O>> {
    move |mut i: I| {
        let mut all = Vec::new();
        while let Ok((rest, x)) = p.parse(i.clone()) {
            all.push(x);
            i = rest;
        }
        Ok((i, all))
    }
}
fn then<I, A, B>(mut p: impl Parser<I, A>, mut q: impl Parser<I, B>) -> impl FnMut(I) -> Res<I, (A, B)> {
    move |i| {
        let (i, a) = p.parse(i)?;
        let (i, b) = q.parse(i)?;
        Ok((i, (a, b)))
    }
}
// What it gives back is only a `Parser`, so its O has to be found there.
fn same<'a, O>(p: impl Parser<&'a str, O>) -> impl Parser<&'a str, O> {
    p
}
fn word(i: &str) -> Res<&str, String> {
    map(take(1), |s: &str| s.to_uppercase())(i)
}
fn number(i: &str) -> Res<&str, u32> {
    let (rest, n) = take(1)(i)?;
    Ok((rest, n.parse::<u32>().map_err(|e| e.to_string())?))
}
fn object(i: &str) -> Res<&str, BTreeMap<String, u32>> {
    map(same(list(then(word, same(number)))), |pairs| pairs.into_iter().collect())(i)
}

fn main() {
    println!("{:?}", object("a1b2c"));
    let r: Res<&[u8], &[u8]> = take(2)(b"012346");
    println!("{:?}", r);
    let r: Res<&[u8], usize> = map(take(9), |x: &[u8]| x.len())(b"01");
    println!("{:?}", r);
    println!("{:?}", list(take(2))("abcde"));
}
