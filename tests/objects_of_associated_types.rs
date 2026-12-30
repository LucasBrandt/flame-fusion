use std::{collections::BTreeMap, convert::{TryFrom, TryInto}, error::Error, fmt::{self, Debug, Display}, ops::*, rc::Rc, str::FromStr};
trait Num { fn num(&self) -> i32; }
trait Mk: Sized { fn mk(n: i32) -> Self; const TAG: i32 = 1; fn tag(&self) -> i32 { Self::TAG } }
impl Num for i32 { fn num(&self) -> i32 { *self % 1000 } } impl Mk for i32 { fn mk(n: i32) -> i32 { n } }
impl Num for String { fn num(&self) -> i32 { self.bytes().map(|b| b as i32).sum::<i32>() % 1000 } } impl Mk for String { fn mk(n: i32) -> String { format!("s{n}") } const TAG: i32 = 5; }
#[derive(Debug, Clone, Copy, PartialEq, Default)] struct A(i32); #[derive(Debug, Clone, PartialEq, Default)] struct B { n: i32 } #[derive(Debug, Clone, Copy, PartialEq)] enum C { X, Y(i32) }
impl Num for A { fn num(&self) -> i32 { self.0 % 1000 } } impl Mk for A { fn mk(n: i32) -> A { A(n) } const TAG: i32 = 6; }
impl Num for B { fn num(&self) -> i32 { self.n % 1000 } } impl Mk for B { fn mk(n: i32) -> B { B { n } } const TAG: i32 = 7; fn tag(&self) -> i32 { Self::TAG + self.n % 2 } }
impl Num for C { fn num(&self) -> i32 { match self { C::X => 1, C::Y(n) => *n % 1000 } } } impl Mk for C { fn mk(n: i32) -> C { if n % 3 == 0 { C::X } else { C::Y(n) } } }
#[derive(Debug, Clone, Copy, PartialEq, Default)] struct W<T>(T); #[derive(Debug, Clone, PartialEq)] struct V2<T, U = i32> { a: T, b: U } #[derive(Debug, Clone, Copy, PartialEq)] struct M<const N: usize>([i32; N]);
impl<T: Num> Num for W<T> { fn num(&self) -> i32 { self.0.num() + 1 } } impl<T: Mk> Mk for W<T> { fn mk(n: i32) -> W<T> { W(T::mk(n + 1)) } const TAG: i32 = T::TAG * 10; }
impl<T: Num, U: Num> Num for V2<T, U> { fn num(&self) -> i32 { (self.a.num() + 2 * self.b.num()) % 1000 } } impl<T: Mk, U: Mk> Mk for V2<T, U> { fn mk(n: i32) -> Self { V2 { a: T::mk(n), b: U::mk(n + 2) } } const TAG: i32 = T::TAG * 7 + U::TAG; }
impl<const N: usize> Num for M<N> { fn num(&self) -> i32 { (self.0.iter().sum::<i32>() + N as i32) % 1000 } } impl<const N: usize> Mk for M<N> { fn mk(n: i32) -> Self { M([n; N]) } const TAG: i32 = N as i32 * 100; }
fn into<T, U: From<T>>(x: T) -> U { x.into() }
trait Tr0<X = Self>: Num { type Out: Debug + Num + Clone; const K: i32 = 50; const NAME: &'static str; fn go(&self, x: X) -> Self::Out; fn twice(&self, x: X) -> String where X: Clone, Self: Sized { let a = self.go(x.clone()); let b = self.go(x); format!("{}{:?}{:?}{}", Self::NAME, a, b, Self::K) } fn stat(x: &X) -> i32 where Self: Sized { Self::K + 1 } }
impl<T: Num + Mk + Clone + Debug + PartialEq> Tr0<M<3>> for V2<T, A> { type Out = V2<T, A>;  const NAME: &'static str = "i1"; fn go(&self, x: M<3>) -> V2<T, A> { <V2<T, A>>::mk((self.num() * 3 + x.num() + 100) % 9973) } }
fn call_Tr0<T: Tr0<X>, X>(t: &T, x: X) -> T::Out { t.go(x) }
trait Go_Tr0<X> { fn dgo(&self, x: X) -> String; fn dname(&self) -> &'static str; } impl<T: Tr0<X>, X> Go_Tr0<X> for T { fn dgo(&self, x: X) -> String { format!("{:?}", self.go(x)) } fn dname(&self) -> &'static str { T::NAME } }
trait Tr1<X>: Mk + Num {  const K: i32 = 50; const NAME: &'static str; fn go(&self, x: X) -> i32; fn twice(&self, x: X) -> String where X: Num + Clone, Self: Sized { let a = self.go(x.clone()); let b = self.go(x); format!("{}{:?}{:?}{}", Self::NAME, a, b, Self::K) } fn stat(x: &X) -> i32 where Self: Sized { Self::K + 1 } }
trait Go_Tr1<X> { fn dgo(&self, x: X) -> String; fn dname(&self) -> &'static str; } impl<T: Tr1<X>, X> Go_Tr1<X> for T { fn dgo(&self, x: X) -> String { format!("{:?}", self.go(x)) } fn dname(&self) -> &'static str { T::NAME } }
impl From<V2<A, String>> for M<3> { fn from(x: V2<A, String>) -> M<3> { <M<3>>::mk((x.num() + 2200) % 9973) } }
#[derive(Debug)] enum Er1 { F0(std::num::ParseIntError), F1(fmt::Error), F2(B), G(Box<Er1>), H }
#[derive(Debug)] enum Er2 { F0(fmt::Error), F1(B), F2(std::num::ParseIntError), G(Box<Er1>), H }
fn f7() { let b: Box<dyn Go_Tr0<M<3>>> = Box::new(call_Tr0(&<V2<A, A> as Mk>::mk(57), <M<3>>::mk(1))); println!("{}{}", b.dgo(into::<V2<A, String>, M<3>>(<V2<A, String>>::mk(3))), b.dname()); }
fn main() {
  print!("f7: "); f7(); println!();
}