// A glob import brings what can be seen from there; a module's own items, private ones too, hide what its glob imports bring.
#![allow(dead_code, unused_imports, unused_macros, non_snake_case, non_local_definitions)]
mod a01 {
    use span::Ident;
    pub fn foo() { use ast::*; let _x = Ident; println!("{}", Ident::x()); match _x(1,2) { ast::TokenKind::Ident(a,b) => println!("{a}{b}") } }
    mod ast { pub use self::TokenKind::*; use super::span::Ident; pub enum TokenKind { Ident(u8,u8) } }
    mod span { pub struct Ident {} impl Ident { pub fn x() -> bool { true } } }
    pub fn main() { foo() }
}
mod a02 {
    fn f() -> i32 { 1 }
    mod a { pub use super::b::*; fn f() -> i32 { 2 } pub fn g() -> i32 { f() } }
    mod b { pub fn f() -> i32 { 3 } }
    pub fn main() { use a::*; println!("{} {}", f(), g()) }
}
mod a03 {
    fn f() -> i32 { 1 }
    mod a { pub use super::c::*; use super::b::*; pub fn g() -> i32 { f() } }
    mod b { pub fn f() -> i32 { 3 } }
    mod c { pub fn h() -> i32 { 4 } }
    pub fn main() { use a::*; println!("{} {} {}", f(), g(), h()) }
}
mod a04 {
    fn f() -> i32 { 1 }
    mod a { pub mod b { pub(super) fn f() -> i32 { 3 } pub fn h() {} } pub fn g() -> i32 { b::f() } }
    pub fn main() { use a::b::*; h(); println!("{} {}", f(), a::g()) }
}
mod a05 {
    fn f() -> i32 { 1 }
    mod a { pub mod b { pub(in crate::a05::a) fn f() -> i32 { 3 } pub fn h() {} } pub fn g() -> i32 { use b::*; f() } }
    pub fn main() { use a::b::*; h(); println!("{} {}", f(), a::g()) }
}
mod a06 {
    fn f() -> i32 { 1 }
    mod a { mod b { pub(super) fn f() -> i32 { 3 } pub fn h() {} } pub use b::*; pub fn g() -> i32 { f() } }
    pub fn main() { use a::*; h(); println!("{} {}", f(), g()) }
}
mod a07 {
    struct D(u8); impl Drop for D { fn drop(&mut self) { println!("d{}", self.0) } }
    mod a { fn drop<T>(_: T) { println!("mine") } pub fn h() { drop(1) } }
    use a::*;
    pub fn main() { let d = D(1); drop(d); h(); println!("end") }
}
mod a08 {
    mod a { pub mod m { pub fn some() -> Option<u8> { Some(3) } } #[derive(Debug)] enum Option { None } pub fn q() { println!("{:?}", Option::None) } }
    use a::*;
    pub fn main() { let x: Option<u8> = m::some(); println!("{x:?}"); q() }
}
mod a12 {
    fn f() -> i32 { 1 }
    mod a { use super::b::*; pub use super::b::*; }
    mod b { pub fn f() -> i32 { 3 } }
    pub fn main() { use a::*; println!("{}", f()) }
}
mod a13 {
    mod a { pub struct S {} fn S() -> i32 { 2 } pub fn g() -> i32 { S() } }
    fn S() -> i32 { 1 }
    pub fn main() { use a::*; let _: a::S = S {}; println!("{} {}", S(), g()) }
}
mod a14 {
    mod a { pub fn S() -> i32 { 2 } struct S { a: i32 } pub fn g() -> i32 { S { a: 4 }.a } }
    struct S { a: i32 }
    pub fn main() { use a::*; println!("{} {} {}", S(), g(), S { a: 5 }.a) }
}
mod a15 {
    mod a { pub struct S(u8); impl S { pub fn new() -> S { S(9) } pub fn g(&self) -> u8 { self.0 } } }
    mod b { pub fn S(x: i32) -> i32 { x * 2 } }
    use a::*; use b::*;
    pub fn main() { let s: S = S::new(); println!("{} {}", s.g(), S(4)) }
}
mod a16 {
    mod a { pub struct S(u8); impl S { pub fn new() -> S { S(9) } pub fn g(&self) -> u8 { self.0 } } }
    fn S(x: i32) -> i32 { x * 2 }
    pub fn main() { use a::*; let s: S = S::new(); println!("{} {}", s.g(), S(4)) }
}
mod a17 {
    mod a { pub struct X {} impl X { pub fn t() -> i32 { 5 } } fn X() -> i32 { 1 } pub fn g() -> i32 { X() } }
    mod b { pub fn X() -> i32 { 3 } }
    use a::X; use b::*;
    pub fn main() { println!("{} {} {}", X(), X::t(), a::g()) }
}
mod a18 {
    mod a { pub mod b { pub fn t() -> i32 { 5 } } pub fn b() -> i32 { 6 } }
    fn b() -> i32 { 1 }
    pub fn main() { use a::b::{self}; println!("{} {}", b(), b::t()) }
}
mod a19 {
    mod a { pub mod b { pub fn t() -> i32 { 5 } } pub fn b() -> i32 { 6 } }
    fn b() -> i32 { 1 }
    pub fn main() { println!("{}", b()); use a::b; println!("{} {}", b(), b::t()) }
}
mod a22 {
    mod a { enum E { V { } } pub use self::F::*; pub enum F { V { x: i32 } } }
    fn V() -> i32 { 1 }
    pub fn main() { use a::*; println!("{}", V()); let F::V { x } = V { x: 3 }; println!("{x}") }
}
mod a28 {
    mod a { struct u8; pub struct u16; impl u16 { pub fn t() -> i32 { 4 } } pub fn g() -> usize { let _ = u8; std::mem::size_of::<u8>() } }
    use a::*;
    pub fn main() { println!("{} {} {}", u8::MAX, u16::t(), g()) }
}
mod a29 {
    mod a { mod inner { pub fn f() -> i32 { 1 } } pub use super::o::*; pub fn g() -> i32 { inner::f() } }
    mod o { pub mod inner { pub fn f() -> i32 { 2 } } }
    mod inner { pub fn f() -> i32 { 3 } }
    pub fn main() { use a::*; println!("{} {}", inner::f(), g()) }
}
mod a30 {
    mod a { mod x { pub fn t() -> i32 { 1 } } pub fn x() -> i32 { 2 } pub fn g() -> i32 { x::t() } }
    mod x { pub fn t() -> i32 { 3 } }
    pub fn main() { use a::*; println!("{} {} {}", x(), x::t(), g()) }
}
mod b12 {
    fn f() -> i32 { 1 }
    mod t { use super::y::*; pub use super::x::*; }
    mod x { pub fn f() -> i32 { 2 } } mod y { pub fn f() -> i32 { 3 } }
    pub fn main() { use t::*; println!("{}", f()) }
}
mod b38 {
    mod a { pub(self) fn f() -> i32 { 2 } pub fn g() -> i32 { f() } }
    fn f() -> i32 { 1 }
    pub fn main() { use a::*; println!("{} {}", f(), g()) }
}
mod b39 {
    mod a { fn drop<T>(_: T) { println!("mine") } pub fn h() { drop(1) } }
    struct D(u8); impl Drop for D { fn drop(&mut self) { println!("d{}", self.0) } }
    pub fn main() { let d = D(1); drop(d); a::h(); println!("end") }
}
mod b41 {
    mod a { pub(crate) mod b { pub(crate) struct P; impl P { pub fn n() -> i32 { 1 } } } pub(super) use b::P; }
    struct P; impl P { fn n() -> i32 { 2 } }
    mod c { pub mod d { pub use crate::b41::a::*; pub fn g() -> i32 { P::n() } } pub fn h() -> i32 { use super::*; P::n() } }
    pub fn main() { println!("{} {}", c::d::g(), c::h()) }
}
mod b42 {
    mod a { pub struct T1(pub u8, pub(crate) Vec<(u8, u8)>); pub mod n { pub struct T2(pub(super) u8); pub fn mk() -> T2 { T2(3) } impl T2 { pub fn v(&self) -> u8 { self.0 } } } pub fn k() -> u8 { use n::*; T2(4).v() } }
    fn T2(x: u8) -> u8 { x + 50 }
    fn T1(x: u8) -> u8 { x + 50 }
    pub fn main() { use a::*; use a::n::*; println!("{} {} {} {}", T1(1, vec![]).0, T2(1), k(), mk().v()) }
}
mod nd08 {
    mod m { pub struct S { pub a: i32 } impl S { pub fn new() -> S { S { a: 1 } } } }
    mod n { pub fn S(a: i32) -> i32 { a } pub const T: i32 = 4; }
    use m::S; use n::S;
    pub fn main() { println!("{} {} {}", S(3), S { a: 5 }.a, S::new().a) }
}
mod nd09 {
    mod m { pub mod s { pub const V: i32 = 1; } } mod n { pub fn s() -> i32 { 2 } }
    use m::s; use n::s;
    pub fn main() { println!("{} {}", s(), s::V) }
}
mod nd10 {
    mod m { pub mod s { pub const V: i32 = 1; } fn s() -> i32 { 9 } pub fn q() -> i32 { s() } } mod n { pub fn s() -> i32 { 2 } }
    use m::s; use n::*;
    pub fn main() { println!("{} {} {}", s(), s::V, m::q()) }
}
mod nd11 {
    mod m { pub(super) struct S(i32, pub i32); impl S { pub fn n() -> S { S(1, 2) } } pub struct G<T, const N: usize>(pub [T; N], pub fn(T) -> Vec<Vec<T>>); pub struct H<T>(pub T, Vec<T>) where T: Clone; pub fn h() -> H<u8> { H(1, vec![]) } }
    fn S(_: i32) -> &'static str { "S" } fn G() -> &'static str { "G" } fn H() -> &'static str { "H" }
    pub fn main() { use m::*; println!("{} {} {} {} {}", S(1), S::n().1, G([1u8], |x| vec![vec![x]]).0[0], H(), h().0) }
}
mod nd12 {
    mod o { pub fn f() -> i32 { 5 } pub fn g() -> i32 { 6 } }
    mod m { pub use self::inner::*; mod inner { pub use crate::nd12::o::*; use crate::nd12::o::f as g; pub fn t() -> i32 { g() } } }
    fn g() -> i32 { 7 }
    pub fn main() { use crate::nd12::m::*; println!("{} {} {}", f(), g(), t()) }
}
fn main() {
    a01::main(); a02::main(); a03::main(); a04::main(); a05::main(); a06::main(); a07::main(); a08::main();
    a12::main(); a13::main(); a14::main(); a15::main(); a16::main(); a17::main(); a18::main(); a19::main();
    a22::main(); a28::main(); a29::main(); a30::main(); b12::main(); b38::main(); b39::main(); b41::main();
    b42::main(); nd08::main(); nd09::main(); nd10::main(); nd11::main(); nd12::main();
}
