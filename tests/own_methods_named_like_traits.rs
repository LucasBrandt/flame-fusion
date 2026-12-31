// `<A as Clone>::clone(&a)` is the method of the trait, whatever A has of its own by that name; `a.clone()` and
// `A::clone(&a)` are its own.
#![allow(warnings)]
use std::borrow::*; use std::fmt; use std::cmp::Ordering; use std::hash::*; use std::ops::*; use std::str::FromStr;
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)] struct A(u8);
impl fmt::Display for A { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str("shown") } }
impl From<u8> for A { fn from(x: u8) -> A { A(x) } }
impl From<A> for u16 { fn from(x: A) -> u16 { 9 } }
impl FromStr for A { type Err = (); fn from_str(s: &str) -> Result<A, ()> { Ok(A(3)) } }
impl AsRef<[u8]> for A { fn as_ref(&self) -> &[u8] { &[1, 2, 3] } }
impl Deref for A { type Target = u8; fn deref(&self) -> &u8 { &self.0 } }
impl IntoIterator for A { type Item = u8; type IntoIter = std::vec::IntoIter<u8>; fn into_iter(self) -> Self::IntoIter { vec![1, 2].into_iter() } }
impl Extend<u8> for A { fn extend<I: IntoIterator<Item = u8>>(&mut self, i: I) { self.0 += 1; } }
impl FromIterator<u8> for A { fn from_iter<I: IntoIterator<Item = u8>>(i: I) -> A { A(i.into_iter().sum()) } }
impl Add for A { type Output = A; fn add(self, o: A) -> A { A(self.0 + o.0) } }
impl Drop for A { fn drop(&mut self) {} }
impl A {
    fn to_owned(&self) -> &'static str { "own to_owned" } fn clone(&self) -> &'static str { "own clone" } fn to_string(&self) -> &'static str { "own to_string" }
    fn eq(&self, _: &A) -> &'static str { "own eq" } fn ne(&self, _: &A) -> &'static str { "own ne" } fn cmp(&self, _: &A) -> &'static str { "own cmp" } fn max(self, _: A) -> &'static str { "own max" }
    fn partial_cmp(&self, _: &A) -> &'static str { "own partial_cmp" } fn lt(&self, _: &A) -> &'static str { "own lt" }
    fn default() -> &'static str { "own default" } fn from(_: u8) -> &'static str { "own from" } fn into(self) -> &'static str { "own into" } fn from_str(_: &str) -> &'static str { "own from_str" }
    fn as_ref(&self) -> &'static str { "own as_ref" } fn deref(&self) -> &'static str { "own deref" } fn into_iter(self) -> &'static str { "own into_iter" } fn borrow(&self) -> &'static str { "own borrow" }
    fn hash<H>(&self, _: &mut H) -> &'static str { "own hash" } fn fmt(&self) -> &'static str { "own fmt" } fn from_iter(_: [u8; 2]) -> &'static str { "own from_iter" } fn add(self, _: A) -> &'static str { "own add" }
    fn extend(&mut self, _: [u8; 1]) -> &'static str { "own extend" } fn try_into(self) -> &'static str { "own try_into" } fn type_id(&self) -> &'static str { "own type_id" }
}
fn a() -> A { A(1) }
struct B;
impl From<B> for u16 { fn from(_: B) -> u16 { 9 } }

fn main() {
    println!("{:?} {:?} {:?}", <A as ToOwned>::to_owned(&a()), ToOwned::to_owned(&a()), a().to_owned());
    println!("{:?} {:?} {:?}", <A as Clone>::clone(&a()), Clone::clone(&a()), a().clone());
    println!("{:?} {:?} {:?}", <A as ToString>::to_string(&a()), ToString::to_string(&a()), a().to_string());
    println!("{:?} {:?} {:?}", <A as PartialEq>::eq(&a(), &a()), PartialEq::eq(&a(), &a()), a().eq(&a()));
    println!("{:?} {:?} {:?}", <A as PartialEq>::ne(&a(), &a()), PartialEq::ne(&a(), &a()), a().ne(&a()));
    println!("{:?} {:?} {:?}", <A as Ord>::cmp(&a(), &a()), Ord::cmp(&a(), &a()), a().cmp(&a()));
    println!("{:?} {:?} {:?}", <A as Ord>::max(a(), a()), Ord::max(a(), a()), a().max(a()));
    println!("{:?} {:?} {:?}", <A as PartialOrd>::partial_cmp(&a(), &a()), PartialOrd::partial_cmp(&a(), &a()), a().partial_cmp(&a()));
    println!("{:?} {:?} {:?}", <A as PartialOrd>::lt(&a(), &a()), PartialOrd::lt(&a(), &a()), a().lt(&a()));
    println!("{:?} {:?}", <A as Default>::default(), A::default());
    println!("{:?} {:?}", <A as From<u8>>::from(4), A::from(4));
    println!("{:?} {:?} {:?}", <A as Into<u16>>::into(a()), Into::<u16>::into(a()), a().into());
    println!("{:?} {:?}", <A as FromStr>::from_str("a"), A::from_str("a"));
    println!("{:?} {:?} {:?}", <A as AsRef<[u8]>>::as_ref(&a()), AsRef::<[u8]>::as_ref(&a()), a().as_ref());
    println!("{:?} {:?} {:?}", <A as Deref>::deref(&a()), Deref::deref(&a()), a().deref());
    println!("{:?} {:?} {:?}", <A as IntoIterator>::into_iter(a()).count(), IntoIterator::into_iter(a()).count(), a().into_iter());
    println!("{:?} {:?} {:?}", <A as Borrow<A>>::borrow(&a()), Borrow::<A>::borrow(&a()), a().borrow());
    println!("{:?} {:?}", <A as FromIterator<u8>>::from_iter([1, 2]), A::from_iter([1, 2]));
    println!("{:?} {:?} {:?}", <A as Add>::add(a(), a()), Add::add(a(), a()), a().add(a()));
    let mut x = a(); println!("{:?} {:?} {:?} {:?}", <A as Extend<u8>>::extend(&mut x, [1]), Extend::extend(&mut x, [1]), x.extend([1]), x);
    let r: Result<u16, _> = <A as TryInto<u16>>::try_into(a()); println!("{:?} {:?}", r, a().try_into());
    let mut h = std::collections::hash_map::DefaultHasher::new(); println!("{:?} {:?}", <A as Hash>::hash(&a(), &mut h), a().hash(&mut h));
    println!("{:?}", [a()].iter().map(<A as Clone>::clone).collect::<Vec<_>>()); println!("{:?}", [a()].iter().map(Clone::clone).collect::<Vec<_>>()); println!("{:?}", [a()].iter().map(A::clone).collect::<Vec<_>>());
    println!("{:?}", [a()].iter().map(<A as ToOwned>::to_owned).collect::<Vec<_>>()); println!("{:?}", [a()].iter().map(ToOwned::to_owned).collect::<Vec<_>>()); println!("{:?}", [a()].iter().map(A::to_owned).collect::<Vec<_>>());
    println!("{:?}", [a()].iter().map(<A as ToString>::to_string).collect::<Vec<_>>()); println!("{:?}", [a()].iter().map(ToString::to_string).collect::<Vec<_>>()); println!("{:?}", [a()].iter().map(A::to_string).collect::<Vec<_>>());
    println!("{:?}", [a()].into_iter().map(<A as IntoIterator>::into_iter).map(|x| x.count()).collect::<Vec<_>>()); println!("{:?}", [a()].into_iter().map(IntoIterator::into_iter).map(|x| x.count()).collect::<Vec<_>>()); println!("{:?}", [a()].into_iter().map(A::into_iter).collect::<Vec<_>>());
    println!("{:?}", [1u8].into_iter().map(<A as From<u8>>::from).collect::<Vec<_>>()); println!("{:?}", [1u8].into_iter().map(A::from).collect::<Vec<_>>());
    println!("{:?}", [a()].into_iter().map(<A as Into<u16>>::into).collect::<Vec<_>>()); println!("{:?}", [a()].into_iter().map(A::into).collect::<Vec<_>>());
    println!("{:?}", [a()].iter().map(<A as Deref>::deref).collect::<Vec<_>>()); println!("{:?}", [a()].iter().map(Deref::deref).collect::<Vec<_>>()); println!("{:?}", [a()].iter().map(A::deref).collect::<Vec<_>>());
    println!("{:?}", ["a"].into_iter().map(<A as FromStr>::from_str).collect::<Vec<_>>()); println!("{:?}", ["a"].into_iter().map(A::from_str).collect::<Vec<_>>());
    println!("{:?}", Some(a()).map_or_else(<A as Default>::default, |x| x)); println!("{:?}", None.unwrap_or_else(A::default)); println!("{:?}", None.unwrap_or_else(<A as Default>::default));
    let r: Result<u16, _> = <B as TryInto<u16>>::try_into(B); println!("{:?}", r);
    let r: Result<u16, _> = B.try_into(); println!("{:?}", r);
    let r: Result<u16, _> = TryInto::try_into(B); println!("{:?}", r);
}
