// Shapes of code that thiserror, serde and serde_json are made of, or write into programs.
#![allow(unused, clippy::all)]

mod skipped_blocks {
    #[derive(PartialEq, Clone, Copy)] enum P { A, B }
    fn sl(a: u8, _b: P) -> bool { a > 0 }
    fn sr(a: u8, _b: P, _c: P, x: u8) -> P { if a > x { P::A } else { P::B } }
    fn f(a: u8, b: P, scan: bool) -> u8 {
        if match a { 1 => true, _ => false } && match a { 1 => scan, _ => !scan } { return 1; }
        if match a { 1 => { true } _ => false, } && match b { P::A | P::B => true, _ => !scan, } && (!scan || sr(a, b, b, 1) != P::A)
            && sl(a, b)
        {
            return 2;
        }
        match a { 9 => return 7, _ => {} }
        3
    }
    pub fn main() { println!("{} {} {} {}", f(1, P::A, true), f(1, P::B, false), f(2, P::A, false), f(5, P::B, true)); }
}

mod cyclic_tables {
    #[derive(Debug, Clone, PartialEq)] enum T { P(char, bool), I(u8) }
    fn sep(tokens: &[T]) -> bool {
        if let Some([T::P(p, j), T::P(q, _)]) = tokens.last_chunk() { *p == ':' && *j && *q == ':' } else { false }
    }
    enum In { K(&'static str), Any } enum Act { Set(&'static [(In, Act); 2]), Dec, Say(fn() -> u8) }
    use Act::*;
    static A: [(In, Act); 2] = [(In::K("a"), Set(&B)), (In::Any, Dec)];
    static B: [(In, Act); 2] = [(In::K("b"), Set(&A)), (In::Any, Say(five))];
    fn five() -> u8 { 5 }
    pub fn main() {
        println!("{} {}", sep(&[T::I(1), T::P(':', true), T::P(':', false)]), sep(&[T::I(1)]));
        let mut s = &A; let mut n = 0;
        for w in ["a", "b", "a", "x"] { for r in s.iter() { if match r.0 { In::K(k) => k == w, In::Any => true } { match r.1 { Set(t) => { s = t; n += 1 } Dec => println!("dec {}", n), Say(f) => println!("say {}", f()) } break; } } }
    }
}

mod variants_and_types {
    #[derive(Debug)] struct Circle { r: u8 } #[derive(Debug)] struct Struct<'a> { s: &'a str } impl<'a> Struct<'a> { fn make(s: &'a str, n: u8) -> Struct<'a> { println!("{}", n); Struct { s } } }
    #[derive(Debug)] enum Shape<'a> { Circle(Circle), Struct(Struct<'a>) }
    impl Circle { fn make(r: u8) -> Circle { Circle { r } } }
    impl<'a> Shape<'a> { fn a() -> Shape<'a> { Shape::Circle(Circle::make(1)) } fn b(s: &'a str) -> Result<Shape<'a>, ()> { match s.len() { 0 => Err(()), 1 => Ok(Shape::Struct(Struct { s })), _ => Ok(Struct::make(s, 1)).map(Shape::Struct) } } }
    pub fn main() { println!("{:?} {:?} {:?}", Shape::a(), Shape::b("a"), Shape::b("bc")); }
}

mod functions_with_methods {
    trait Run { type Out; fn run(self, s: &str) -> Self::Out; }
    impl<F: FnOnce(&str) -> Result<T, String>, T> Run for F { type Out = Result<T, String>; fn run(self, s: &str) -> Result<T, String> { self(s) } }
    fn len(s: &str) -> Result<usize, String> { Ok(s.len()) }
    struct A; impl A { fn m(s: &str) -> Result<char, String> { s.chars().next().ok_or("none".to_string()) } }
    pub fn main() { println!("{:?} {:?} {:?} {:?}", len.run("abc"), A::m.run(""), (|s: &str| Ok::<_, String>(s.to_uppercase())).run("x"), len.run("ab")); }
}

mod names_by_case {
    #[derive(Debug, Clone)] #[allow(non_camel_case_types)] struct transparent { a: u8 }
    #[derive(Debug, Clone)] struct Transparent { b: u8, k: transparent }
    mod kw { #[allow(non_camel_case_types)] #[derive(Debug)] pub struct r#use; #[derive(Debug)] pub struct Use(pub u8); }
    pub fn main() { println!("{:?} {:?} {:?}", Transparent { b: 1, k: transparent { a: 2 } }.clone(), kw::r#use, kw::Use(1)); }
}

mod cells_by_value {
    #[derive(Debug)] enum F { N(Vec<u8>), U(u8), E }
    impl F { fn iter_mut(&mut self) -> std::slice::IterMut<'_, u8> { match self { F::N(v) => v.iter_mut(), F::U(x) => std::slice::from_mut(x).iter_mut(), F::E => [].iter_mut() } } }
    impl<'a> IntoIterator for &'a mut F { type Item = &'a mut u8; type IntoIter = std::slice::IterMut<'a, u8>; fn into_iter(self) -> Self::IntoIter { self.iter_mut() } }
    trait N { fn n(self) -> u8; } impl N for &mut u8 { fn n(self) -> u8 { *self += 1; *self } } impl N for &mut F { fn n(self) -> u8 { *self = F::U(self.iter_mut().count() as u8); 1 } }
    struct S { f: F, c: u8 }
    fn go(s: &mut S) { for x in &mut s.f { *x += 1; } println!("{:?}", s.f); for x in s.f.into_iter() { *x *= 2; } println!("{:?} {} {}", s.f, s.c.n(), (&mut s.c).n()); s.f.n(); println!("{:?} {}", s.f, s.c); }
    pub fn main() { let mut s = S { f: F::N(vec![1, 2]), c: 1 }; go(&mut s); s.f = F::U(5); go(&mut s); s.f = F::E; go(&mut s); }
}

mod copies_out_of_places {
    #[derive(Debug, Clone)] struct Attr(String);
    #[derive(Copy, Clone, Debug)] struct Span { inner: Sp } #[derive(Copy, Clone, Debug)] enum Sp { A(u8), B }
    impl Drop for Attr { fn drop(&mut self) { println!("drop {}", self.0); } }
    #[derive(Copy, Clone, Debug)] struct From<'a> { o: &'a Attr, span: Span }
    struct F<'a> { from: Option<From<'a>>, k: Attr }
    fn v(f: &F) -> usize { let mut n = 0; for _ in 0..2 { if let Some(from) = f.from { n += from.o.0.len(); if n > 100 { return 0; } } if let Some(x) = &f.from { println!("{:?}", x.span); } } n }
    pub fn main() { let a = Attr("abc".into()); let f = F { from: Some(From { o: &a, span: Span { inner: Sp::A(1) } }), k: Attr("k".into()) }; println!("{}", v(&f)); println!("{:?} {:?}", f.from, Sp::B); }
}

mod used_up_by_closures {
    struct D(u8); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
    fn eat(d: D, n: u8) -> u8 { d.0 + n }
    fn make(d: D) -> impl FnOnce(u8) -> u8 { |n| if n == 0 { 0 } else { eat(d, n) } }
    fn call(f: impl FnOnce(u8) -> u8, n: u8) -> u8 { println!("calling"); f(n) }
    fn run(mut f: impl FnMut(u8), n: u8) { f(n); f(n + 1) }
    fn wrap(f: impl FnMut(u8)) -> impl FnOnce(u8) { |n| run(f, n) }
    pub fn main() {
        println!("{}", make(D(1))(2)); { let _f = make(D(4)); println!("made"); }
        let d = D(5); let e = D(6); println!("{}", call(|n| { println!("{}", e.0); eat(d, n) }, 1)); println!("after {}", e.0);
        let mut t = 0; let g = D(7); wrap(|n| { t += n + g.0; })(1); println!("{}", t);
    }
}

mod whole_places {
    #[derive(Debug)] enum T { G(u8), I(u8), P }
    impl T { fn bump(&mut self) { match self { T::G(x) | T::I(x) => *x += 1, T::P => *self = T::I(0) } } }
    fn a(mut t: T) -> T { match &mut t { T::G(g) => *g = 9, other => other.bump() } t }
    fn b(t: &mut T) { match t { T::G(g) => *g = 8, other => { other.bump(); other.bump() } } }
    fn c(v: &mut Vec<T>) { match v.last_mut() { Some(T::G(_)) => {} Some(other) => other.bump(), None => {} } match &mut v[0] { x if matches!(x, T::P) => x.bump(), other => *other = T::G(1) } }
    struct S { t: T, n: u8 }
    fn d(s: &mut S) { match &mut s.t { other => other.bump() } match &mut s.n { 3 => {} n => *n += 1 } match s.t { ref mut q => q.bump() } }
    pub fn main() { println!("{:?} {:?}", a(T::I(1)), a(T::P)); let mut t = T::P; b(&mut t); println!("{:?}", t); let mut v = vec![T::P, T::P]; c(&mut v); println!("{:?}", v); c(&mut v); println!("{:?}", v); let mut s = S { t: T::P, n: 2 }; d(&mut s); d(&mut s); println!("{:?} {}", s.t, s.n); }
}

mod boxes_as_functions {
    struct D(&'static str); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
    struct E { m: Vec<D> }
    impl E { fn f(o: Option<u8>) -> Option<Box<dyn Fn(u8) -> u8>> { o.map(|n| Box::new(move |x| x + n) as Box<dyn Fn(u8) -> u8>) } }
    pub fn main() { let v: Vec<Box<u8>> = vec![1u8, 2].into_iter().map(Box::new).collect(); println!("{:?}", v); let o = Some(D("a")).map(Box::new); println!("{}", o.is_some()); println!("{}", E::f(Some(1)).unwrap()(2)); let r: Result<Box<u8>, ()> = Ok(3u8).map(Box::new); println!("{:?}", r); }
}

mod parameters_hide_items {
    pub trait Float { fn hi(&self) -> u8 { 1 } } pub struct Item; pub const N: usize = 3;
    trait Bits { fn bits(self) -> u64; fn zero() -> Self; } impl Bits for f64 { fn bits(self) -> u64 { self.to_bits() } fn zero() -> f64 { 0.0 } }
    fn w<Float>(v: Float) -> (u64, u64) where Float: Bits + Copy { (v.bits(), Float::zero().bits()) }
    struct W<Item> { i: Item } impl<Item: Clone> W<Item> { fn get(&self) -> Item { self.i.clone() } fn arr<const N: usize>(&self) -> [Item; N] { std::array::from_fn(|_| self.get()) } }
    impl Float for Item {} impl W<u8> { fn n() -> usize { N } }
    pub fn main() { println!("{:?} {} {:?} {} {}", w(1.0), W { i: 2u8 }.get(), W { i: 'x' }.arr::<2>(), Item.hi(), W::n()); }
}

mod self_in_lengths {
    struct T { data: [u8; if Self::ON { Self::N * 2 } else { 0 }], next: Option<Box<Self>> } impl T { const ON: bool = cfg!(not(foo)); const N: usize = 3; const fn new() -> Self { let mut data = [0u8; if Self::ON { Self::N * 2 } else { 0 }]; let mut i = 0; while i < data.len() && Self::ON { data[i] = i as u8 * 2; i += 1; } T { data, next: None } } }
    static S: T = T::new();
    pub fn main() { println!("{:?} {}", S.data, S.next.is_none()); }
}

mod constants_through_traits {
    use std::mem::MaybeUninit;
    pub trait Integer: private::Sealed { const LEN: usize; }
    mod private { pub trait Sealed: Copy { #[doc(hidden)] type Buffer: 'static; #[doc(hidden)] fn write(self, buf: &mut Self::Buffer) -> usize; } }
    macro_rules! imp { ($S:ident, $U:ident) => { const _: () = { impl Integer for $U { const LEN: usize = $U::MAX.ilog10() as usize + 1; } impl private::Sealed for $U { type Buffer = [MaybeUninit<u8>; Self::LEN]; fn write(self, buf: &mut Self::Buffer) -> usize { buf.len() } } impl Integer for $S { const LEN: usize = $S::MAX.ilog10() as usize + 2; } impl private::Sealed for $S { type Buffer = [MaybeUninit<u8>; Self::LEN]; fn write(self, buf: &mut Self::Buffer) -> usize { Self::LEN - $U::LEN + buf.len() } } }; } }
    imp!(i8, u8); imp!(i64, u64); imp!(i128, u128);
    macro_rules! size { ($t:ty as $p:ident #[cfg(target_pointer_width = $w:literal)]) => { #[cfg(target_pointer_width = $w)] impl Integer for $t { const LEN: usize = <$p as Integer>::LEN; } #[cfg(target_pointer_width = $w)] impl private::Sealed for $t { type Buffer = <$p as private::Sealed>::Buffer; fn write(self, buf: &mut Self::Buffer) -> usize { (self as $p).write(buf) } } } }
    size!(isize as i32 #[cfg(target_pointer_width = "32")]); size!(isize as i64 #[cfg(target_pointer_width = "64")]); size!(usize as u64 #[cfg(target_pointer_width = "64")]);
    struct B { bytes: [MaybeUninit<u8>; i128::LEN] }
    fn go<I: Integer>(i: I) -> usize { let mut b = B { bytes: [MaybeUninit::uninit(); i128::LEN] }; i.write(unsafe { &mut *(&mut b.bytes as *mut [MaybeUninit<u8>; i128::LEN]).cast::<I::Buffer>() }) }
    pub fn main() { println!("{} {} {} {} {}", go(1u8), go(1i8), go(1u64), go(1usize), go(1i128)); println!("{} {}", <usize as Integer>::LEN, u128::LEN); }
}

mod bounds_decide_into {
    use std::ops::{Shl, Shr, Sub, BitAnd};
    trait UInt: Copy + From<u8> + From<bool> + Shl<u8, Output = Self> + Shr<i32, Output = Self> + BitAnd<Output = Self> + Sub<Output = Self> + PartialEq + Into<u64> {}
    impl UInt for u32 {} impl UInt for u64 {}
    trait Fl: Sized { const N: i32; type Sig: UInt; const BIT: Self::Sig; fn bits(self) -> Self::Sig; fn neg(b: Self::Sig) -> bool { (b >> (Self::N - 1)) != Self::Sig::from(0) } fn sig(b: Self::Sig) -> Self::Sig { b & (Self::BIT - Self::Sig::from(1)) } fn exp(b: Self::Sig) -> i64 { (b << 1u8 >> (Self::N - 11)).into() as i64 } }
    impl Fl for f32 { const N: i32 = 32; type Sig = u32; const BIT: u32 = 1 << 23; fn bits(self) -> u32 { self.to_bits() } }
    impl Fl for f64 { const N: i32 = 64; type Sig = u64; const BIT: u64 = 1 << 52; fn bits(self) -> u64 { self.to_bits() } }
    fn go<F: Fl>(f: F) -> (bool, u64, i64) { let b = f.bits(); (F::neg(b), F::sig(b).into(), F::exp(b)) }
    pub fn main() { println!("{:?} {:?}", go(1.5f32), go(-2.25f64)); }
}

mod recursive_hash {
    use std::hash::{Hash, Hasher}; use std::collections::{HashSet, BTreeMap};
    #[derive(Hash, PartialEq, Eq, Debug, Clone)] enum V { N, B(bool), S(String), A(Vec<V>), O(BTreeMap<String, V>), P(Box<Pair>) }
    #[derive(Hash, PartialEq, Eq, Debug, Clone)] struct Pair { a: V, b: Option<Box<Pair>> }
    struct H(Vec<u8>); impl Hasher for H { fn finish(&self) -> u64 { self.0.len() as u64 } fn write(&mut self, b: &[u8]) { self.0.extend_from_slice(b) } }
    pub fn main() { let v = V::A(vec![V::N, V::B(true), V::S("x".into()), V::O([("k".to_string(), V::A(vec![V::N]))].into()), V::P(Box::new(Pair { a: V::N, b: Some(Box::new(Pair { a: V::B(false), b: None })) }))]); let mut h = H(vec![]); v.hash(&mut h); println!("{:?}", h.0); let mut s = HashSet::new(); println!("{} {} {}", s.insert(v.clone()), s.insert(v), s.insert(V::N)); }
}

mod std_by_glob {
    mod lib { mod core { pub use std::*; } pub use self::core::{cmp, result, option, fmt}; pub use self::core::fmt::{Debug, Display}; pub use std::collections::BTreeMap; }
    mod private { pub use crate::std_by_glob::lib::result::Result::{self, Ok, Err}; pub use crate::std_by_glob::lib::option::Option::{self, Some, None}; pub use crate::std_by_glob::lib::fmt; pub use crate::std_by_glob::lib::cmp::Ordering; }
    pub mod p2 { pub use crate::std_by_glob::private::*; }
    use self::p2 as q;
    struct A; impl q::fmt::Display for A { fn fmt(&self, f: &mut q::fmt::Formatter) -> q::fmt::Result { f.write_str("A") } }
    fn f(x: q::Option<u8>) -> q::Result<u8, String> { match x { q::Some(n) if n > 3 => q::Ok(n), q::Some(_) => q::Err("small".into()), q::None => q::Err("none".into()) } }
    pub fn main() { println!("{:?} {:?} {:?} {}", f(q::Some(4)), f(q::Option::Some(1)), f(q::Option::None), A); println!("{:?}", 1.cmp(&2) == q::Ordering::Less); match f(None) { q::Result::Ok(_) => {} q::Err(e) => println!("{}", e) } }
}

mod deserializers {
    use std::marker::PhantomData;
    #[derive(Debug)] struct MyErr(String);
    trait DeErr: Sized { fn custom(s: &str) -> Self; } impl DeErr for MyErr { fn custom(s: &str) -> Self { MyErr(s.to_string()) } }
    trait De<'de>: Sized { type Error: DeErr; fn any<V: Vis<'de>>(self, v: V) -> Result<V::Value, Self::Error>; }
    trait Vis<'de>: Sized { type Value; fn num<E: DeErr>(self, n: i64) -> Result<Self::Value, E> { let _ = n; Err(E::custom("no")) } }
    struct Src<'a> { n: &'a i64 } impl<'de, 'a> De<'de> for &'a mut Src<'de> { type Error = MyErr; fn any<V: Vis<'de>>(self, v: V) -> Result<V::Value, MyErr> { v.num(*self.n) } }
    struct Con<E> { n: i64, e: PhantomData<E> } impl<E> Con<E> { fn new(n: i64) -> Self { Con { n, e: PhantomData } } }
    impl<'de, E: DeErr> De<'de> for Con<E> { type Error = E; fn any<V: Vis<'de>>(self, v: V) -> Result<V::Value, E> { v.num(self.n + 1) } }
    trait Dz<'de>: Sized { fn de<__D>(d: __D) -> Result<Self, __D::Error> where __D: De<'de>; }
    #[derive(Debug)] struct Ev(i64);
    impl<'de> Dz<'de> for Ev { fn de<__D>(d: __D) -> Result<Self, __D::Error> where __D: De<'de> {
      struct Tag; impl<'de> Vis<'de> for Tag { type Value = (u8, i64); fn num<E: DeErr>(self, n: i64) -> Result<(u8, i64), E> { if n > 9 { Err(E::custom("big")) } else { Ok((n as u8 % 2, n)) } } }
      let (t, c) = De::any(d, Tag)?; let d = Con::<__D::Error>::new(c);
      match t { 0 => { struct V<'de> { m: PhantomData<Ev>, l: PhantomData<&'de ()> } impl<'de> Vis<'de> for V<'de> { type Value = Ev; fn num<E: DeErr>(self, n: i64) -> Result<Ev, E> { Ok(Ev(n)) } } De::any(d, V { m: PhantomData::<Ev>, l: PhantomData }) } _ => Err(<__D::Error as DeErr>::custom("odd")) } } }
    pub fn main() { for n in [4, 5, 10] { println!("{:?}", Ev::de(&mut Src { n: &n })); } }
}

mod enum_access {
    use std::marker::PhantomData;
    #[derive(Debug)] struct MyErr(String);
    trait Seed<'de>: Sized { type Value; fn go<D: Src<'de>>(self, d: D) -> Result<Self::Value, D::Error>; }
    trait Src<'de>: Sized { type Error; fn n(self) -> Result<u8, Self::Error>; }
    trait Dz<'de>: Sized { fn de<D: Src<'de>>(d: D) -> Result<Self, D::Error>; }
    impl<'de, T: Dz<'de>> Seed<'de> for PhantomData<T> { type Value = T; fn go<D: Src<'de>>(self, d: D) -> Result<T, D::Error> { T::de(d) } }
    impl<'de> Dz<'de> for u8 { fn de<D: Src<'de>>(d: D) -> Result<u8, D::Error> { d.n() } }
    trait EnumAccess<'de>: Sized { type Error; type Variant: VariantAccess<'de, Error = Self::Error>; fn variant_seed<V>(self, s: V) -> Result<(V::Value, Self::Variant), Self::Error> where V: Seed<'de>; #[inline] fn variant<V>(self) -> Result<(V, Self::Variant), Self::Error> where V: Dz<'de> { self.variant_seed(PhantomData) } }
    trait VariantAccess<'de>: Sized { type Error; fn unit(self) -> Result<(), Self::Error>; fn newt_seed<T>(self, s: T) -> Result<T::Value, Self::Error> where T: Seed<'de>; fn newt<T>(self) -> Result<T, Self::Error> where T: Dz<'de> { self.newt_seed(PhantomData) } }
    struct R { v: Vec<u8> } struct De<'a> { r: &'a mut R }
    impl<'de, 'a> Src<'de> for &'a mut R { type Error = MyErr; fn n(self) -> Result<u8, MyErr> { self.v.pop().ok_or(MyErr("end".into())) } }
    impl<'de, 'a> EnumAccess<'de> for De<'a> { type Error = MyErr; type Variant = Self; fn variant_seed<V>(self, s: V) -> Result<(V::Value, Self), MyErr> where V: Seed<'de> { let v = s.go(&mut *self.r)?; Ok((v, self)) } }
    impl<'de, 'a> VariantAccess<'de> for De<'a> { type Error = MyErr; fn unit(self) -> Result<(), MyErr> { Ok(()) } fn newt_seed<T>(self, s: T) -> Result<T::Value, MyErr> where T: Seed<'de> { s.go(self.r) } }
    #[derive(Debug)] enum K { A, B(u8) } struct Vis;
    impl Vis { fn visit_enum<'de, __A>(self, data: __A) -> Result<K, __A::Error> where __A: EnumAccess<'de> { match EnumAccess::variant(data)? { (0u8, v) => { VariantAccess::unit(v)?; Ok(K::A) } (_, v) => Result::map(VariantAccess::newt::<u8>(v), K::B) } } }
    pub fn main() { let mut r = R { v: vec![7, 1, 0] }; println!("{:?} {:?} {:?}", Vis.visit_enum(De { r: &mut r }), Vis.visit_enum(De { r: &mut r }), Vis.visit_enum(De { r: &mut r })); }
}

mod generic_errors {
    trait Er: Sized { fn custom(s: &str) -> Self; } #[derive(Debug)] struct My(String); impl Er for My { fn custom(s: &str) -> My { My(s.into()) } }
    trait Acc { type Error: Er; fn next(&mut self) -> Result<Option<u8>, Self::Error>; }
    struct L(Vec<u8>); impl Acc for L { type Error = My; fn next(&mut self) -> Result<Option<u8>, My> { if self.0.len() > 3 { Err(My("long".into())) } else { Ok(self.0.pop()) } } }
    fn missing<V: Default, E: Er>(f: &str, bad: bool) -> Result<V, E> { if bad { Err(E::custom(f)) } else { Ok(V::default()) } }
    fn go<A: Acc>(mut a: A) -> Result<(u8, u16), A::Error> { let x = match a.next()? { Some(v) => v, None => missing("x", true)? }; let y = missing("y", false)?; Ok((x, y)) }
    pub fn main() { println!("{:?} {:?} {:?}", go(L(vec![1])), go(L(vec![])), go(L(vec![1; 5]))); let c = || -> Result<u8, My> { Ok(missing::<u8, _>("z", true)? + 1) }; println!("{:?}", c()); }
}

mod unchecked {
    use std::mem::MaybeUninit;
    fn f(n: u32, buf: &mut [MaybeUninit<u8>; 10]) -> usize { let mut o = buf.len(); let mut r = n; while r > 9 { o -= 1; unsafe { buf.get_unchecked_mut(o).write(b'0' + (r % 10) as u8); } r /= 10; } o -= 1; let last = r as u8; unsafe { buf.get_unchecked_mut(o).write(b'0' + last) }; buf[0].write(1); o }
    unsafe fn s(buf: &[MaybeUninit<u8>], o: usize) -> &str { let w = unsafe { buf.get_unchecked(o..) }; unsafe { std::str::from_utf8_unchecked(&*(w as *const [MaybeUninit<u8>] as *const [u8])) } }
    pub fn main() { let (mut v, mut n) = (vec![P { x: 1 }, P { x: 2 }], vec![1, 2]); g(&mut v, &mut n); println!("{:?} {:?}", v, n); let mut b = [MaybeUninit::<u8>::uninit(); 10]; let o = f(1234, &mut b); println!("{} {}", o, unsafe { s(&b, o) }); }
    #[derive(Debug, Clone)] struct P { x: u8 }
    #[allow(dead_code)] fn g(v: &mut Vec<P>, n: &mut Vec<u8>) { unsafe { v.get_unchecked_mut(1).x += 1; let p = v.get_unchecked_mut(0); p.x = 7; *p = P { x: p.x + 1 }; *n.get_unchecked_mut(0) += 1; let q = n.get_unchecked_mut(1); *q = 9; } }
}

mod serializers {
    use std::collections::BTreeMap; use std::fmt::Display;
    trait Ser: Sized { type Ok; type Error; type SSeq: SSeq<Ok = Self::Ok, Error = Self::Error>; type SMap: SMap<Ok = Self::Ok, Error = Self::Error>;
     fn seq(self, n: Option<usize>) -> Result<Self::SSeq, Self::Error>; fn map(self, n: Option<usize>) -> Result<Self::SMap, Self::Error>; fn s(self, s: &str) -> Result<Self::Ok, Self::Error>;
     fn collect_map<K, V, I>(self, iter: I) -> Result<Self::Ok, Self::Error> where K: S, V: S, I: IntoIterator<Item = (K, V)> { let mut iter = iter.into_iter(); let mut m = match self.map(Some(iter.size_hint().0)) { Ok(v) => v, Err(e) => return Err(e) }; match iter.try_for_each(|(k, v)| m.entry(&k, &v)) { Ok(v) => v, Err(e) => return Err(e) }; m.end() } }
    trait SSeq { type Ok; type Error; fn elem<T: ?Sized + S>(&mut self, t: &T) -> Result<(), Self::Error>; fn end(self) -> Result<Self::Ok, Self::Error>; }
    trait SMap { type Ok; type Error; fn key<T: ?Sized + S>(&mut self, t: &T) -> Result<(), Self::Error>; fn entry<K: ?Sized + S, V: ?Sized + S>(&mut self, k: &K, v: &V) -> Result<(), Self::Error> { self.key(k)?; self.key(v) } fn end(self) -> Result<Self::Ok, Self::Error>; }
    trait S { fn ser<Z: Ser>(&self, z: Z) -> Result<Z::Ok, Z::Error>; }
    impl<'a, T: ?Sized + S> S for &'a T { fn ser<Z: Ser>(&self, z: Z) -> Result<Z::Ok, Z::Error> { (**self).ser(z) } }
    impl S for u8 { fn ser<Z: Ser>(&self, z: Z) -> Result<Z::Ok, Z::Error> { z.s(&self.to_string()) } } impl S for String { fn ser<Z: Ser>(&self, z: Z) -> Result<Z::Ok, Z::Error> { z.s(self) } }
    impl<T: S> S for Vec<T> { fn ser<Z: Ser>(&self, z: Z) -> Result<Z::Ok, Z::Error> { let mut q = z.seq(Some(self.len()))?; for x in self { q.elem(x)?; } q.end() } }
    impl<K: S, V: S> S for BTreeMap<K, V> { fn ser<Z: Ser>(&self, z: Z) -> Result<Z::Ok, Z::Error> { z.collect_map(self) } }
    struct W { out: String } enum Comp<'a> { M { w: &'a mut W, first: bool } }
    impl<'a> Ser for &'a mut W { type Ok = (); type Error = String; type SSeq = Comp<'a>; type SMap = Comp<'a>; fn seq(self, _: Option<usize>) -> Result<Comp<'a>, String> { self.out.push('['); Ok(Comp::M { w: self, first: true }) } fn map(self, _: Option<usize>) -> Result<Comp<'a>, String> { self.out.push('{'); Ok(Comp::M { w: self, first: true }) } fn s(self, s: &str) -> Result<(), String> { self.out.push_str(s); Ok(()) } }
    impl<'a> SSeq for Comp<'a> { type Ok = (); type Error = String; fn elem<T: ?Sized + S>(&mut self, t: &T) -> Result<(), String> { match self { Comp::M { w, first } => { if !*first { w.out.push(','); } *first = false; t.ser(&mut **w) } } } fn end(self) -> Result<(), String> { match self { Comp::M { w, .. } => { w.out.push(']'); Ok(()) } } } }
    impl<'a> SMap for Comp<'a> { type Ok = (); type Error = String; fn key<T: ?Sized + S>(&mut self, t: &T) -> Result<(), String> { match self { Comp::M { w, .. } => { w.out.push(':'); t.ser(&mut **w) } } } fn end(self) -> Result<(), String> { match self { Comp::M { w, .. } => { w.out.push('}'); Ok(()) } } } }
    fn show<T: S>(t: &T) -> impl Display { let mut w = W { out: String::new() }; t.ser(&mut w).unwrap(); w.out }
    pub fn main() { let m: BTreeMap<String, Vec<u8>> = [("a".to_string(), vec![1, 2])].into(); println!("{} {}", show(&m), show(&vec![m.clone(), m])); }
}

mod options_in_results {
    struct E(Box<u8>); impl Drop for E { fn drop(&mut self) { println!("drop {}", self.0); } } #[derive(Debug, Clone, Copy)] struct P(u8);
    fn peek(n: u8) -> Result<Option<u8>, E> { if n > 9 { Err(E(Box::new(n))) } else if n > 0 { Ok(Some(n)) } else { Ok(None) } }
    fn p(n: u8) -> Result<(Option<P>, Option<E>), E> { Ok((Some(P(n)), if n > 1 { Some(E(Box::new(n))) } else { None })) }
    fn ws(n: u8) -> Result<Option<u8>, E> { let mut n = n; loop { match match peek(n) { Ok(v) => v, Err(e) => return Err(e) } { Some(7 | 8) => n -= 1, other => return Ok(other) } } }
    fn q(n: u8) -> Option<P> { match p(n) { Ok((x, _)) => x, Err(_) => None } }
    pub fn main() { for n in [0, 3, 8, 12] { println!("{:?}", ws(n).ok()); } println!("{:?} {:?}", q(1), q(2)); }
}

mod classes_of_ruby {
    #[derive(Copy, Clone, Debug, PartialEq)] struct Symbol(&'static str);
    #[derive(Clone, Debug, PartialEq, PartialOrd, Eq, Ord, Hash)] struct Range { a: u8 } #[derive(Clone, Debug, PartialEq)] enum Array { A(Symbol), B { r: Range } }
    mod m { #[derive(Clone, Debug, PartialEq)] pub struct Integer { pub c: char } }
    pub fn main() { all(); let s = Symbol("x"); let t = s; println!("{:?} {:?} {}", s.clone(), t, s == t); let a = Array::B { r: Range { a: 1 } }; println!("{:?} {} {:?}", a.clone(), a == Array::A(s), m::Integer { c: 'c' }.clone()); println!("{:?} {:?}", 'c'.clone(), 5.clone()); }
    trait Shout { fn shout(&self) -> String; } impl Shout for char { fn shout(&self) -> String { format!("{}!", self) } } impl Shout for Symbol { fn shout(&self) -> String { format!("{}?", self.0) } } impl Shout for u8 { fn shout(&self) -> String { "8".into() } }
    #[allow(dead_code)] fn all() { println!("{} {} {}", 'a'.shout(), Symbol("b").shout(), 5u8.shout()); }
}

fn main() {
    skipped_blocks::main();
    cyclic_tables::main();
    variants_and_types::main();
    functions_with_methods::main();
    names_by_case::main();
    cells_by_value::main();
    copies_out_of_places::main();
    used_up_by_closures::main();
    whole_places::main();
    boxes_as_functions::main();
    parameters_hide_items::main();
    self_in_lengths::main();
    constants_through_traits::main();
    bounds_decide_into::main();
    recursive_hash::main();
    std_by_glob::main();
    deserializers::main();
    enum_access::main();
    generic_errors::main();
    unchecked::main();
    serializers::main();
    options_in_results::main();
    classes_of_ruby::main();
}
