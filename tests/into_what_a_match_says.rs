use std::borrow::Cow;
struct Dec<'a>(&'a [u8]);
impl<'a> From<Dec<'a>> for Cow<'a, [u8]> {
    fn from(d: Dec<'a>) -> Self { if d.0.len() > 2 { Cow::Owned(d.0[1..].to_vec()) } else { Cow::Borrowed(d.0) } }
}
struct Enc<'a>(&'a [u8]);
impl<'a> From<Enc<'a>> for Cow<'a, str> { fn from(d: Enc<'a>) -> Self { Cow::Owned(format!("{:?}", d.0)) } }
impl Iterator for Dec<'_> { type Item = u8; fn next(&mut self) -> Option<u8> { let (a, b) = self.0.split_first()?; self.0 = b; Some(*a) } }
fn dec(b: &[u8]) -> Dec<'_> { Dec(b) }
fn look(c: Cow<'_, [u8]>) -> Cow<'_, str> {
    match c {
        Cow::Borrowed(b) => String::from_utf8_lossy(b),
        Cow::Owned(b) => Cow::Owned(String::from_utf8(b).unwrap()),
    }
}
fn all(b: &[u8]) -> Cow<'_, str> {
    let replaced: Cow<[u8]> = Cow::Borrowed(b);
    look(match dec(&replaced).into() {
        Cow::Owned(vec) => Cow::Owned(vec),
        Cow::Borrowed(_) => replaced,
    })
}
// A `From` for some kinds of a type says nothing about those for others.
#[derive(Debug)]
struct Holder<T>(T);
impl From<i32> for Holder<u8> {
    fn from(n: i32) -> Self {
        Holder(n as u8)
    }
}
fn at(v: &[u32], i: usize) -> Option<u32> {
    if i >= v.len() {
        let _: [String; 0] = [const { panic!() }; 0]; // nobody gets to that
        return None;
    }
    Some(v[i])
}
fn main() {
    println!("{:?} {:?} {:?}", Holder::from(300), at(&[1], 0), at(&[1], 1));
    println!("{} {}", all(b"abcd"), all(b"xy"));
    let c: Cow<[u8]> = dec(b"hello").into();
    println!("{:?}", c);
    let c: Cow<str> = Enc(b"hello").into();
    println!("{:?}", c);
}
