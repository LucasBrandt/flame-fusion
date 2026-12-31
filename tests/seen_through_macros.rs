// The same for macros and prelude names, and for what macros write: a glob import may have been there first.
#![allow(dead_code, unused_imports, unused_macros, non_snake_case, non_local_definitions)]
mod c01 {
    mod a { macro_rules! k { () => { 2 } } use k as n; pub fn g() -> i32 { n!() } }
    mod c { macro_rules! k { () => { 3 } } pub(crate) use k as n; }
    use a::*; use c::*;
    pub fn main() { println!("{} {}", n!(), g()) }
}
mod c02 {
    mod x { macro_rules! k { () => { 2 } } pub(crate) use k; }
    mod y { macro_rules! k { () => { 3 } } pub(crate) use k; }
    mod a { pub(crate) use super::x::*; use super::y::k as q; pub fn g() -> i32 { q!() + k!() } }
    mod b { use super::x::*; pub fn h() -> i32 { k!() } }
    use a::*; use b::*;
    pub fn main() { println!("{} {} {}", k!(), g(), h()) }
}
mod c03 {
    mod x { macro_rules! k { () => { 2 } } pub(crate) use k; }
    mod y { macro_rules! k { () => { 3 } } pub(crate) use k; }
    mod a { pub(crate) use super::x::*; use super::y::k; pub fn g() -> i32 { k!() } }
    use y::*;
    pub fn main() { use a::*; println!("{} {}", k!(), g()) }
}
mod c04 {
    mod a { macro_rules! vec { ($($x:tt)*) => { 5 } } use vec as _unused; pub fn g() -> i32 { vec![1] } macro_rules! print2 { () => {} } }
    use a::*;
    pub fn main() { println!("{:?} {}", vec![1, 2], g()) }
}
mod c05 {
    mod x { macro_rules! k { () => { 2 } } pub(crate) use k as vec; }
    mod a { use super::x::vec; pub fn g() -> i32 { vec!() } }
    use a::*;
    pub fn main() { println!("{:?} {}", vec![1, 2], g()) }
}
mod c06 {
    mod x { macro_rules! k { ($($t:tt)*) => { 2 } } pub(crate) use k as vec; }
    use x::vec;
    pub fn main() { println!("{:?}", vec![1, 2]) }
}
mod c08 {
    macro_rules! k { () => { 1 } }
    mod x { macro_rules! k { () => { 2 } } pub(crate) use k; pub fn a() -> i32 { k!() } }
    pub fn main() { println!("{} {}", k!(), x::a()); { use x::k; println!("{}", x::k!()); let _ = 0; } }
}
mod c11 {
    mod x { pub mod n { pub fn v() -> i32 { 1 } } }
    mod y { mod n { pub fn v() -> i32 { 2 } } pub fn u() -> i32 { n::v() } }
    use x::*; use y::*;
    mod z { use super::*; pub fn w() -> i32 { n::v() } }
    pub fn main() { use n::v; println!("{} {} {}", v(), u(), z::w()) }
}
mod c12 {
    mod x { pub(in crate::c12::x) mod n { pub fn v() -> i32 { 1 } } pub mod q { use super::*; pub fn w() -> i32 { n::v() } } }
    mod n { pub fn v() -> i32 { 3 } }
    mod z { use super::n; use super::x::*; pub fn w() -> i32 { n::v() + q::w() } }
    pub fn main() { use x::*; println!("{} {} {}", n::v(), q::w(), z::w()) }
}
mod c13 {
    mod x { pub trait T { const C: i32 = 1; fn t() -> i32 { 1 } } impl T for u8 {} }
    mod y { trait T { fn t() -> i32 { 2 } } impl T for u8 {} pub fn g() -> i32 { u8::t() } }
    use x::*; use y::*;
    pub fn main() { println!("{} {} {}", u8::t(), <u8 as T>::t(), g()) }
}
mod c14 {
    mod x { #[derive(Debug, Default)] pub struct P { pub a: u8 } pub mod inner { #[derive(Debug, Default)] pub(super) struct P { pub b: u8 } pub fn z() {} } pub fn g() { use inner::*; z(); println!("{:?}", P::default()) } }
    #[derive(Debug, Default)] struct P { c: u8 }
    pub fn main() { use x::inner::*; z(); println!("{:?} {:?}", P { c: 1 }, x::P::default()); x::g() }
}
mod c15 {
    pub mod p { pub mod q { pub(in crate::c15::p) const K: &str = "q"; pub const L: &str = "l"; pub mod r { pub use super::*; } } pub mod s { use super::q::r::*; pub fn k() -> &'static str { K } } pub use s::k; }
    const K: &str = "root";
    pub fn main() { use p::q::r::*; println!("{} {} {}", K, L, p::k()) }
}
mod c16 {
    mod a { pub use self::b::*; mod b { pub fn f() -> i32 { 1 } pub(super) fn h() -> i32 { 2 } } pub fn all() -> i32 { f() + h() } }
    mod c { pub fn h() -> i32 { 30 } }
    use a::*; use c::*;
    pub fn main() { println!("{} {} {}", f(), h(), all()) }
}
mod c17 {
    mod a { pub enum E { X, Y } use E::X; pub use E::Y; pub fn g(e: &E) -> i32 { match e { X => 1, Y => 2 } } }
    const X: i32 = 10;
    pub fn main() { use a::*; let e = a::E::X; println!("{} {} {}", g(&e), g(&Y), X); match 10 { X => println!("ten"), _ => println!("no") } }
}
mod c18 {
    mod a { #[derive(Debug, Clone, Copy, PartialEq)] pub struct U; pub mod b { #[derive(Debug)] pub(super) struct U; pub fn o() -> String { format!("{:?}", U) } } pub fn o2() -> String { use b::*; format!("{:?} {}", U, o()) } }
    use a::b::*;
    use a::*;
    pub fn main() { let u = U; if let U = u { println!("{:?} {} {}", u, o(), o2()) } }
}
mod c19 {
    mod a { use std::fmt::Error; #[derive(Debug)] pub enum E { Error(u8), Z } pub use E::*; pub fn g() -> Result<(), Error> { Ok(()) } }
    use a::*;
    pub fn main() { println!("{:?} {:?}", g(), a::E::Error(1)); let _ = Z; }
}
mod c20 {
    mod a { pub mod b { #[derive(Debug)] pub struct Wrapping(pub u8); } use std::num::Wrapping; pub use b::*; pub fn g() -> i32 { Wrapping(3).0 } }
    fn Wrapping(x: u8) -> u8 { x + 1 }
    pub fn main() { use a::*; println!("{} {:?}", g(), Wrapping(3)) }
}
mod c21 {
    mod k { pub const E: i32 = 4; #[derive(Debug)] pub struct T; }
    mod a { use std::f64::consts::E; pub use super::k::T as E2; pub mod q { #[derive(Debug, Default)] pub struct E { pub x: u8 } } pub use q::*; pub fn g() -> f64 { E } pub fn h() -> E { E { x: 1 } } }
    pub fn main() { use a::*; println!("{:?} {} {:?} {:?} {}", E { x: 2 }, g(), h(), E2, k::E) }
}
mod c22 {
    mod a { fn size_of<T>() -> usize { 99 } pub fn g() -> usize { size_of::<u8>() } }
    pub fn main() { println!("{} {}", size_of::<u32>(), a::g()) }
}
mod c23 {
    mod a { fn Ok<T>(t: T) -> T { t } pub fn g() -> i32 { Ok(3) } pub fn Some(x: i32) -> i32 { x * 2 } }
    pub fn main() { let r: Result<i32, ()> = Ok(1); println!("{:?} {} {:?}", r, a::g(), Some(1)); { use a::Some; println!("{}", Some(4)); } }
}
mod c24 {
    macro_rules! make { ($v:vis $n:ident $x:expr) => { $v fn $n() -> i32 { $x } } }
    mod a { make!(pub f 1); make!(g 2); make!(pub(super) h 3); pub mod b { make!(pub(super) i 4); make!(pub j 5); } pub fn s() -> i32 { g() + b::i() } }
    fn g() -> i32 { 20 } fn i() -> i32 { 40 }
    pub fn main() { use a::*; use a::b::*; println!("{} {} {} {} {} {}", f(), g(), h(), i(), j(), s()) }
}
mod c25 {
    mod a { extern "C" { fn abs(x: i32) -> i32; pub fn labs(x: i64) -> i64; } pub fn g() -> i32 { unsafe { abs(-3) } } }
    fn abs(_: i32) -> i32 { 77 }
    pub fn main() { use a::*; println!("{} {} {}", abs(-1), g(), unsafe { labs(-4) }) }
}
mod c26 {
    use std::fmt::{self};
    mod m { pub fn fmt() -> i32 { 3 } }
    use m::*;
    struct S; impl fmt::Display for S { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "S") } }
    pub fn main() { println!("{} {}", fmt(), S) }
}
mod c27 {
    mod a { pub(super) use std::collections::BTreeMap as Map; }
    mod b { use std::collections::HashMap as Map; pub fn g() -> usize { Map::<u8, u8>::new().len() } }
    use a::*; use b::*;
    pub fn main() { let mut m = Map::new(); for i in [3, 1, 2, 9, 8, 7, 4] { m.insert(i, i); } println!("{:?} {}", m, g()) }
}
mod c28 {
    fn f() -> i32 { 1 }
    pub fn main() { mod a { fn f() -> i32 { 2 } pub fn g() -> i32 { f() } } use a::*; println!("{} {}", f(), g()); { fn f() -> i32 { 3 } mod b { pub fn f() -> i32 { 4 } } use b::*; println!("{}", f()) } }
}
mod c29 {
    mod a { static S: i32 = 4; pub fn g() -> i32 { S } } mod b { pub static S: i32 = 6; }
    use a::*; use b::*;
    pub fn main() { let r = &S; println!("{} {}", r, g()) }
}
mod c30 {
    mod a { #[derive(Debug)] pub enum E { A { x: i32 }, B(i32), C } pub use E::*; }
    fn A() -> i32 { 1 }
    pub fn main() { use a::*; let v = match 3 { A => A + 1 }; println!("{v} {:?} {:?} {:?} {}", A { x: 1 }, B(1), C, A()) }
}
mod f01 {
    mod a { use std::eprintln as println; pub fn g() { println!("err") } }
    use a::*;
    pub fn main() { println!("out"); g() }
}
mod f03 {
    mod a { macro_rules! k { () => { 1 } } pub(self) use k as text; pub mod b { pub(in crate::f03::a) use super::text; pub fn g() -> i32 { text!() } } pub fn h() -> i32 { use b::*; text!() } }
    macro_rules! text { () => { 5 } }
    pub fn main() { use a::b::*; println!("{} {} {}", text!(), g(), a::h()) }
}
mod f04 {
    mod a { macro_rules! k { () => { 1 } } pub(self) use k as text; pub mod b { pub(in crate::f04::a) use super::text; pub fn g() -> i32 { text!() } } }
    mod z { macro_rules! k { () => { 5 } } pub(crate) use k as text; }
    use z::*;
    pub fn main() { use a::b::*; println!("{} {}", text!(), g()) }
}
mod f05 {
    mod a { macro_rules! k { () => { 1 } } pub(crate) use k as f; } mod b { pub(crate) fn f() -> i32 { 2 } pub mod c { pub const f: i32 = 3; pub struct f {} impl f { pub fn n() -> i32 { 4 } } } }
    use a::f; use b::*;
    pub fn main() { println!("{} {}", f!(), f()); { use b::c::f; println!("{} {} {}", f, f::n(), f!()) } }
}
mod f08 {
    mod a { pub fn max(a: i32, b: i32) -> i32 { a * b } }
    mod b { use std::cmp::max; pub fn m() -> i32 { max(3, 4) } }
    use a::*; use b::*; 
    mod c { use std::cmp::*; use super::a::max; pub fn m2() -> i32 { max(3, 4) + min(1, 2) } }
    pub fn main() { println!("{} {} {}", max(3, 4), m(), c::m2()) }
}
mod f09 {
    mod a { pub type R<T> = Result<T, u8>; type Result<T, E> = std::result::Result<Option<T>, E>; pub fn f() -> R<i32> { Ok(Some(1)) } }
    use a::*;
    fn g() -> Result<i32, u8> { Ok(2) }
    pub fn main() { println!("{:?} {:?}", f(), g()) }
}
mod f10 {
    mod a { fn vec() -> i32 { 3 } pub fn go() -> i32 { let vec = || 4; { use self::*; vec() } } }
    pub fn main() { println!("{}", a::go()) }
}
mod f11 {
    mod a { pub static mut N: i32 = 0; pub fn n() -> i32 { unsafe { N } } } mod b { static mut N: i32 = 100; pub fn m() -> i32 { unsafe { N += 1; N } } }
    pub fn main() { use a::*; use b::*; unsafe { N += 5; } println!("{} {}", n(), m()) }
}
mod f12 {
    const MAX: u8 = 9;
    mod a { pub const MAX: u8 = 1; pub const MIN: u8 = 0; }
    fn f(x: u8) -> &'static str { use a::*; match x { MIN => "min", MAX => "max", _ => "other" } }
    pub fn main() { println!("{} {} {}", f(0), f(1), f(9)); println!("{}", MAX); }
}
mod t1 {
    mod a { #[derive(Debug)] pub enum E { V(u8) } pub use E::V; } mod b { pub use super::a::*; #[derive(Debug)] struct V; } fn V(x: u8) -> u8 { x + 3 } pub fn main() { use b::*; println!("{:?}", V(1)) }
}
mod t3 {
    mod a { pub fn f() -> i32 { 1 } } mod b { pub use super::a::*; #[derive(Debug)] struct f; } fn f() -> i32 { 3 } pub fn main() { use b::*; println!("{:?}", f()) }
}
mod t4 {
    mod a { pub fn f() -> i32 { 1 } } mod b { pub use super::a::*; macro_rules! m { () => { fn f() -> i32 { 2 } } } m!(); pub fn g() -> i32 { f() } } fn f() -> i32 { 3 } pub fn main() { use b::*; println!("{:?} {}", f(), g()) }
}
mod t5 {
    mod a { pub fn f() -> i32 { 1 } } mod b { pub use super::a::*; macro_rules! m { () => { pub fn f() -> i32 { 2 } } } m!(); pub fn g() -> i32 { f() } } fn f() -> i32 { 3 } pub fn main() { use b::*; println!("{:?} {}", f(), g()) }
}
mod t6 {
    mod a { pub fn f() -> i32 { 1 } } mod b { pub use super::a::*; #[derive(Debug)] struct f; } mod c { pub use super::b::*; } pub fn main() { println!("{:?}", c::f()) }
}
mod t7 {
    mod a { pub struct T; impl T { pub fn n() -> i32 { 1 } } } mod b { pub use super::a::*; #[derive(Debug)] struct T {} } struct T; impl T { fn n() -> i32 { 3 } } pub fn main() { use b::*; println!("{:?}", T::n()) }
}
mod t8 {
    mod a { pub struct T; impl T { pub fn n() -> i32 { 1 } } } mod b { pub use super::a::*; #[derive(Debug)] pub(super) struct T {} impl T { pub fn n() -> i32 { 2 } } } struct T; impl T { fn n() -> i32 { 3 } } pub fn main() { use b::*; println!("{:?}", T::n()) }
}
mod t9 {
    mod a { pub fn f() -> i32 { 1 } } mod b { pub use super::a::*; #[inline] fn f() -> i32 { 2 } #[cfg(all())] fn h() {} #[test] fn t() {} } fn f() -> i32 { 3 } pub fn main() { use b::*; println!("{:?}", f()) }
}
mod s1 {
    mod a { pub fn f() -> i32 { 1 } } mod b { pub use super::a::*; fn f() -> i32 { 2 } pub fn g() -> i32 { f() } } fn f() -> i32 { 3 } pub fn main() { use b::*; println!("{} {}", f(), g()) }
}
mod s2 {
    mod a { pub enum E { V(u8) } pub use E::V; } mod b { pub use super::a::*; struct V; } fn V(x: u8) -> u8 { x + 3 } pub fn main() { use b::*; println!("{}", V(1)) }
}
mod s3 {
    mod a { pub enum E { V(u8) } pub use E::V; } mod b { pub use super::a::*; fn V() {} } fn V(x: u8) -> u8 { x + 3 } pub fn main() { use b::*; println!("{}", V(1)) }
}
mod s4 {
    mod a { pub fn V(x: u8) -> u8 { x + 5 } } mod b { pub use super::a::*; struct V; } fn V(x: u8) -> u8 { x + 3 } pub fn main() { use b::*; println!("{}", V(1)) }
}
fn main() {
    c01::main(); c02::main(); c03::main(); c04::main(); c05::main(); c06::main(); c08::main(); c11::main();
    c12::main(); c13::main(); c14::main(); c15::main(); c16::main(); c17::main(); c18::main(); c19::main();
    c20::main(); c21::main(); c22::main(); c23::main(); c24::main(); c25::main(); c26::main(); c27::main();
    c28::main(); c29::main(); c30::main(); f01::main(); f03::main(); f04::main(); f05::main(); f08::main();
    f09::main(); f10::main(); f11::main(); f12::main(); t1::main(); t3::main(); t4::main(); t5::main();
    t6::main(); t7::main(); t8::main(); t9::main(); s1::main(); s2::main(); s3::main(); s4::main();
}
