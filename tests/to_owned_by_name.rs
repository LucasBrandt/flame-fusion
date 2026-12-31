// `ToOwned::to_owned` in all its spellings: a reference to a reference gives a reference, a slice a Vec.
use std::borrow::{Cow, ToOwned};
fn sz<T>(t: T) -> (usize, &'static str) { (std::mem::size_of_val(&t), std::any::type_name::<T>()) }
#[derive(Clone, Debug)] struct A(u8);
impl A { fn to_owned(&self) -> u8 { 77 } }
struct B; impl ToOwned for B { type Owned = u16; fn to_owned(&self) -> u16 { 5 } } impl std::borrow::Borrow<B> for u16 { fn borrow(&self) -> &B { &B } }
#[derive(Clone)] struct C;
fn main() {
    let s: &[u8] = &[1, 2];
    println!("{:?}", sz(ToOwned::to_owned(s)));
    println!("{:?}", sz(ToOwned::to_owned("ab")));
    println!("{:?}", sz(ToOwned::to_owned(&"ab")));
    println!("{:?}", sz(ToOwned::to_owned(&s)));
    println!("{:?}", sz(ToOwned::to_owned(&[1u8, 2])));
    println!("{:?}", sz(ToOwned::to_owned(&vec![1u8, 2])));
    println!("{:?}", sz(ToOwned::to_owned(&A(1))));
    println!("{:?}", sz(A(1).to_owned()));
    println!("{:?}", sz(A::to_owned(&A(1))));
    println!("{:?}", sz(<A as ToOwned>::to_owned(&A(1))));
    println!("{:?}", sz(ToOwned::to_owned(&B)));
    println!("{:?}", sz(<B as ToOwned>::to_owned(&B)));
    println!("{:?}", sz(B.to_owned()));
    println!("{:?}", sz(<[u8]>::to_owned(s)));
    println!("{:?}", sz(<[u8] as ToOwned>::to_owned(s)));
    println!("{:?}", sz(str::to_owned("a")));
    println!("{:?}", sz(<str as ToOwned>::to_owned("a")));
    println!("{:?}", sz(<[u8]>::to_vec(s)));
    println!("{:?}", [s].iter().map(|x| *x).map(<[u8]>::to_owned).map(sz).max());
    println!("{:?}", [s].iter().map(|x| *x).map(<[u8] as ToOwned>::to_owned).map(sz).max());
    println!("{:?}", ["a"].iter().map(|x| *x).map(str::to_owned).map(sz).max());
    println!("{:?}", ["a"].iter().map(|x| *x).map(<str as ToOwned>::to_owned).map(sz).max());
    println!("{:?}", ["a"].iter().map(ToOwned::to_owned).map(sz).max());
    println!("{:?}", [A(1)].iter().map(ToOwned::to_owned).map(sz).max());
    println!("{:?}", [A(1)].iter().map(A::to_owned).map(sz).max());
    println!("{:?}", [B].iter().map(ToOwned::to_owned).map(sz).max());
    println!("{:?}", [B].iter().map(B::to_owned).map(sz).max());
    println!("{:?}", [C].iter().map(C::to_owned).map(sz).max());
    let c: Cow<[u8]> = s.into(); println!("{:?}", sz(c.clone().into_owned())); println!("{:?}", sz(Cow::into_owned(c.clone()))); println!("{:?}", sz(ToOwned::to_owned(&c)));
    let b: Box<[u8]> = s.into(); println!("{:?} {:?}", sz(ToOwned::to_owned(&b)), sz(b.to_owned()));
    let b: Box<[u8]> = s.into(); println!("{:?}", sz((*b).to_owned()));
    let b: std::rc::Rc<[u8]> = s.into(); println!("{:?} {:?} {:?}", sz(ToOwned::to_owned(&b)), sz(ToOwned::to_owned(&*b)), sz(b.to_owned()));
    let f = <[u8]>::to_owned; println!("{:?}", sz(f(s)));
    let f = ToOwned::to_owned; println!("{:?}", sz(f(s)));
    let mut v = s.to_owned(); v.push(3); println!("{:?} {:?}", v, s);
}
