// Which trait's function, method or constant it is where several have one of that name: the one imported in that block or module.
#![allow(dead_code, unused_imports, unused_macros, non_snake_case, non_local_definitions)]
mod i2 {
    mod t { pub trait Tr { fn m(&self) -> i32 { 1 } fn s() -> i32 { 1 } } impl Tr for u8 {} }
    mod u { pub trait Ur { fn m(&self) -> i32 { 2 } fn s() -> i32 { 2 } } impl Ur for u8 {} }
    pub fn main() { { use t::Tr; println!("{} {}", 5u8.m(), u8::s()); } { use u::Ur; println!("{} {}", 5u8.m(), u8::s()); let f: fn() -> i32 = u8::s; let g = <u8>::s; println!("{} {} {}", f(), g(), Some(3u8).map(|x| x.m() + u8::s()).unwrap()); } }
}
mod i3 {
    mod t { pub trait Tr { const C: i32 = 1; type A; } impl Tr for u8 { type A = u16; } }
    mod u { pub trait Ur { const C: i32 = 2; } impl Ur for u8 {} }
    pub fn main() { { use t::Tr; println!("{}", u8::C); } { use u::Ur; println!("{} {}", u8::C, match 2 { u8::C => "two", _ => "no" }); } }
}
mod i4 {
    mod t { pub trait Tr { const C: i32 = 1; } impl Tr for u8 { } }
    mod u { pub trait Ur { const C: i32 = 2; fn m(&self) -> i32 { u8::C } } impl Ur for u8 {} }
    use u::Ur;
    pub fn main() { println!("{} {}", u8::C, 1u8.m()); { use t::Tr; } }
}
mod i5 {
    mod a { pub trait T { const C: i32 = 1; fn s() -> i32 { 1 } } impl T for u8 {} pub fn g() -> i32 { u8::C + u8::s() } }
    mod b { pub trait U { const C: i32 = 10; fn s() -> i32 { 10 } } impl U for u8 {} pub fn g() -> i32 { u8::C + u8::s() } }
    pub fn main() { println!("{} {}", a::g(), b::g()); }
}
mod h1 {
    mod m3 { pub trait F { fn told(&self) -> i32 { 6 } } impl F for u8 {} }
    mod m10 { pub mod m13 { pub trait A { fn told(&self) -> i32 { 15 } } impl A for u8 {} pub fn t() -> i32 { 5u8.told() } } }
    mod m11 { pub mod m13 { use crate::h1::m3::F; pub fn t() -> i32 { 5u8.told() } pub mod q { use crate::h1::m10::m13::A; pub fn t() -> i32 { 5u8.told() } } } }
    pub fn main() { println!("{} {} {}", m10::m13::t(), m11::m13::t(), m11::m13::q::t()) }
}
mod h2 {
    mod m3 { pub trait f { fn told(&self) -> i32 { 6 } } impl f for u8 {} }
    mod m10 { pub mod m13 { pub trait A { fn told(&self) -> i32 { 15 } } impl A for u8 {} pub fn t() -> i32 { 5u8.told() } } }
    mod m11 { pub mod m13 { use crate::h2::m3::f; pub fn t() -> i32 { 5u8.told() } pub mod q { use crate::h2::m10::m13::A; pub fn t() -> i32 { 5u8.told() } } } }
    pub fn main() { println!("{} {} {}", m10::m13::t(), m11::m13::t(), m11::m13::q::t()) }
}
mod h3 {

    pub struct Told<const N: i32>; impl<const N: i32> Told<N> { pub fn id() -> i32 { N } }
    fn A() -> i32 { 1 }
    pub const f: i32 = 2;
    mod m3 { pub fn who() -> i32 { 3 }
    type B = crate::h3::Told<4>;
    pub(in crate) trait f { fn told(&self) -> i32 { 6 } } impl f for u8 {}
    macro_rules! m7 { () => { 7 } } use m7 as B;
    pub(in crate) use crate::h3::m3::m8::*;
    mod m8 { pub fn who() -> i32 { 8 }
    const f: i32 = 9;
    pub fn ask_m3_m8() {
    }
    }
    pub fn ask_m3() { self::m8::ask_m3_m8();
    }
    }
    mod m10 { pub fn who() -> i32 { 10 }
    pub(crate) fn f() -> i32 { 11 }
    pub(super) type g = crate::h3::Told<12>;
    pub use crate::h3::m16::*;
    pub use crate::h3::m16::*;
    mod m13 { pub fn who() -> i32 { 13 }
    pub(super) fn g() -> i32 { 14 }
    pub(in crate::h3::m10) trait A { fn told(&self) -> i32 { 15 } } impl A for u8 {}
    use crate::h3::*;
    pub fn ask_m10_m13() {
    println!("{}", 5u8.told());
    }
    }
    pub fn ask_m10() { self::m13::ask_m10_m13();
    }
    }
    mod m16 { pub fn who() -> i32 { 16 }
    pub(crate) trait f { fn told(&self) -> i32 { 17 } } impl f for u8 {}
    pub struct A(pub i32); impl A { pub fn id() -> i32 { 19 } }
    use crate::h3::f;
    use crate::h3::m3::*;
    pub fn ask_m16() {
    }
    }
    pub fn ask() { self::m3::ask_m3(); self::m10::ask_m10(); self::m16::ask_m16();
    }
    pub fn main() {
        ask();
    }
}
mod j1 {
    // Three modules that import each other, and what comes in on the far side.
    mod a { pub trait T { fn m(&self) -> i32 { 1 } } impl T for u8 {} pub use crate::j1::c::*; pub fn g() -> i32 { 5u8.n() } }
    mod b { pub trait U { fn n(&self) -> i32 { 2 } } impl U for u8 {} pub use crate::j1::a::*; pub fn h() -> i32 { 5u8.m() } }
    mod c { pub use crate::j1::b::*; pub fn i() -> i32 { 5u8.m() * 10 + 5u8.n() } }
    mod d { pub trait V { fn n(&self) -> i32 { 3 } fn m(&self) -> i32 { 4 } } impl V for u8 {} pub fn j() -> i32 { 5u8.m() * 10 + 5u8.n() } }
    pub fn main() { println!("{} {} {} {}", c::g(), a::h(), b::i(), d::j()); }
}
mod k1 {
    mod a { pub trait T { fn m(&self) -> i32 { 1 } } impl T for u8 {} }
    mod b { pub struct T; }
    mod c { pub use crate::k1::b::*; pub use crate::k1::a::*; }
    use c::*;
    pub fn main() { println!("{}", 5u8.m()); }
}
mod k2 {

    mod a { macro_rules! w { () => { pub trait T { fn m(&self) -> i32 { 1 } } impl T for u8 {} } } w!(); }
    mod b { macro_rules! w { () => { pub trait T { fn m(&self) -> i32 { 2 } } impl T for u8 {} } } w!(); }
    mod c { pub use crate::k2::b::*; pub use crate::k2::a::*; }
    mod d { pub use crate::k2::a::*; pub use crate::k2::b::*; }
    pub fn main() { { use c::*; println!("{}", 5u8.m()); } { use d::*; println!("{}", 5u8.m()); } }
}
mod k4 {
    mod a { macro_rules! w { () => { pub trait T { fn m(&self) -> i32 { 1 } } impl T for u8 {} } } w!(); }
    mod b { #[derive(Clone)] struct T; pub use crate::k4::a::*; }
    mod c { pub use crate::k4::b::*; pub fn g() -> i32 { 5u8.m() } pub fn h<X: T>(x: X) -> i32 { x.m() } }
    mod d { pub trait U { fn m(&self) -> i32 { 9 } } impl U for u8 {} }
    pub fn main() { println!("{} {}", c::g(), c::h(6u8)); }
}
mod k5 {
    mod a { pub trait T { fn m(&self) -> i32 { 1 } } impl T for u8 {} }
    mod b { macro_rules! w { () => { pub trait T { fn m(&self) -> i32 { 2 } } impl T for u8 {} } } w!(); pub use crate::k5::a::*; }
    mod c { pub trait T { fn m(&self) -> i32 { 3 } } impl T for u8 {} }
    mod d { pub use crate::k5::b::*; pub use crate::k5::c::*; pub fn g() -> i32 { 5u8.m() } }
    mod e { pub use crate::k5::c::*; pub use crate::k5::b::*; pub fn g() -> i32 { 5u8.m() } }
    pub fn main() { println!("{} {}", d::g(), e::g()); }
}
mod k6 {
    pub static A: i32 = 1; pub const B: i32 = 2;
    mod a { #[derive(Clone)] pub struct A(i32); pub use crate::k6::*; fn f() -> A { A(3) } }
    mod b { pub use crate::k6::a::*; pub fn g() -> i32 { A + B } }
    mod c { #[derive(Clone)] pub struct B(i32); pub use crate::k6::*; fn f() -> B { B(3) } }
    mod d { pub use crate::k6::c::*; pub fn g() -> i32 { A * 10 + B } }
    pub fn main() { println!("{} {}", b::g(), d::g()); }
}
mod k7 {
    mod z { pub fn g() -> i32 { 1 } }
    mod a { macro_rules! w { () => { pub fn f() -> i32 { 2 } } } w!(); }
    mod b { use crate::k7::a::f as g; pub use crate::k7::z::*; pub fn h() -> i32 { g() } }
    fn g() -> i32 { 3 }
    pub fn main() { use b::*; println!("{} {}", g(), h()); }
}
mod k8 {

    mod a { macro_rules! w { () => { pub fn f() -> i32 { 1 } } } w!(); }
    mod b { pub fn f() -> i32 { 2 } }
    mod c { pub use crate::k8::a::*; use crate::k8::b::*; }
    mod e { pub fn f() -> i32 { 3 } }
    mod d { use crate::k8::c::*; use crate::k8::e::*; pub fn g() -> i32 { f() } }
    pub fn main() { println!("{}", d::g()); }
}
mod v1 {

    mod a { pub trait T { fn m(&self) -> i32 { 1 } } impl T for u8 {} }
    mod b { pub struct T; }
    mod c { use crate::v1::b::*; pub use crate::v1::a::*; }
    mod d { pub trait U { fn m(&self) -> i32 { 2 } } impl U for u8 {} }
    mod e { use crate::v1::c::*; use crate::v1::d::*; pub fn g() -> i32 { 5u8.m() } }
    pub fn main() { println!("{}", e::g()); }
}
mod v3 {

    mod a { pub trait T { fn m(&self) -> i32 { 1 } } impl T for u8 {} }
    mod b { pub struct T; pub fn f() {} }
    mod c { pub use crate::v3::a::*; use crate::v3::b::*; pub fn g() -> i32 { 5u8.m() } }
    mod c2 { use crate::v3::b::*; pub use crate::v3::a::*; pub fn g() -> i32 { 5u8.m() } }
    mod d { pub trait U { fn m(&self) -> i32 { 2 } } impl U for u8 {} }
    mod e { use crate::v3::c::*; pub fn h() -> i32 { 5u8.m() } }
    mod e2 { pub use crate::v3::b::*; use crate::v3::a::*; pub fn h() -> i32 { 5u8.m() } }
    mod e3 { use crate::v3::e2::*; pub fn h() -> i32 { 5u8.m() } }
    pub fn main() { println!("{} {} {} {}", c::g(), c2::g(), e::h(), e3::h()); }
}
mod v4 {
    mod a { pub trait T { fn m(&self) -> i32 { 1 } } impl T for u8 {} }
    mod b { pub struct S; }
    mod r { pub use crate::v4::b::S as T; }
    mod c { use crate::v4::r::*; pub use crate::v4::a::*; pub fn g() -> i32 { 5u8.m() } }
    mod d { pub trait U { fn m(&self) -> i32 { 2 } } impl U for u8 {} }
    mod e { use crate::v4::c::*; use crate::v4::d::*; pub fn g() -> i32 { 5u8.m() } }
    pub fn main() { println!("{} {}", c::g(), e::g()); }
}
mod yf {
    mod nan { use std::num::FpCategory as Fp; pub fn f() { println!("{}", matches!(1f64.classify(), Fp::Normal)); } } fn g() -> std::num::TryFromIntError { panic!() } pub fn main() { nan::f(); let _ = std::num::Wrapping(1); let _: Result<i32, std::num::ParseIntError> = "1".parse(); }
}
fn main() {
    i2::main(); i3::main(); i4::main(); i5::main(); h1::main(); h2::main(); h3::main(); j1::main();
    k1::main(); k2::main(); k4::main(); k5::main(); k6::main(); k7::main(); k8::main(); v1::main();
    v3::main(); v4::main(); yf::main();
}
