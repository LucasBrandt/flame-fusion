// Which trait's function, method or constant it is where several have one of that name, and which type: the one imported in that block or module.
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
mod zc {

    struct D {} impl D { pub fn id() -> i32 { 1 } }
    
    mod m12 { pub use crate::zc::*; use crate::zc::m21::*; }
    mod m14 { pub fn a() -> i32 { use crate::zc::m12::*; u8::tell() } }
    mod m21 { macro_rules! w { () => { pub(crate) trait D { fn tell() -> i32 { 22 } } impl D for u8 {} } } w!(); }
    pub fn main() { println!("{}", m14::a()); }
}
mod zf {

    struct D {} impl D { pub fn id() -> i32 { 1 } }
    mod m5 { pub mod g {} pub mod m12 { use crate::zf::m19::m21::*; pub use crate::zf::*; } }
    mod m14 { pub fn a() -> i32 { use crate::zf::m5::m12::*; u8::tell() } }
    mod m19 { trait C { fn tell() -> i32 { 20 } } impl C for u8 {} 
    pub mod m21 { macro_rules! w { () => { pub(crate) trait D { fn tell() -> i32 { 22 } } impl D for u8 {} } } w!(); } }
    pub fn main() { println!("{}", m14::a()); }
}
mod zl {

    mod t { macro_rules! w { () => { pub struct D {} impl D { pub fn id() -> i32 { 1 } } } } w!(); }
    mod m5 { pub mod m12 { pub use crate::zl::t::*; use crate::zl::m19::m21::*; pub fn a() -> i32 { u8::tell() } } pub fn b() -> i32 { use self::m12::*; u8::tell() } }
    mod m14 { pub fn a() -> i32 { use crate::zl::m5::m12::*; u8::tell() } }
    mod m19 { trait C { fn tell() -> i32 { 20 } } impl C for u8 {} 
    pub mod m21 { macro_rules! w { () => {  pub(crate) trait D { fn tell() -> i32 { 22 } } impl D for u8 {} } } w!(); } }
    pub fn main() { println!("{} {} {}", m14::a(), m5::m12::a(), m5::b()); }
}
mod xa {

    pub struct Q; impl Q { pub fn id() -> i32 { 19 } }
    mod m3 { pub(crate) use crate::xa::m22::m26::*; }
    mod m7 { #[derive(Clone)] pub enum B { A } impl B { pub fn id() -> i32 { 8 } } }
    mod g { type B = crate::xa::Q; pub fn a() -> i32 { use crate::xa::m3::*; B::id() } }
    mod m22 { mod B { } pub mod m26 { pub(crate) use crate::xa::m7::*; pub use crate::xa::m22::*; } }
    pub fn main() { println!("{}", g::a()); }
}
mod xb {

    pub struct Q; impl Q { pub fn id() -> i32 { 19 } }
    mod m3 { pub(crate) use crate::xb::m22::m26::*; }
    mod m7 { #[derive(Clone)] pub enum B { A } impl B { pub fn id() -> i32 { 8 } } }
    mod g { type B = crate::xb::Q; pub fn a() -> i32 { use crate::xb::m3::*; B::id() } }
    mod m22 { struct B; pub mod m26 { pub(crate) use crate::xb::m7::*; pub use crate::xb::m22::*; } }
    pub fn main() { println!("{}", g::a()); }
}
mod xf {

    #[derive(Clone)] struct D {} impl D { pub fn id() -> i32 { 1 } }
    use crate::xf::m13::m17::*;
    mod m4 { use crate::xf::m9::*; pub(crate) use crate::xf::*; }
    mod m9 { trait C { fn tell() -> i32 { 12 } } impl C for u8 {} pub(super) use crate::xf::m13::*; }
    mod m13 { pub(crate) trait D { fn tell() -> i32 { 14 } } impl D for u8 {} pub mod m17 { pub use crate::xf::m13::*; } }
    pub fn main() { println!("{}", { use crate::xf::m4::*; u8::tell() }); }
}
mod xi {

    use crate::xi::m24::m30::D as C;
    mod m13 { pub trait C { fn tell() -> i32 { 14 } } impl C for u8 {} }
    mod m17 { macro_rules! w { () => { trait C { fn tell() -> i32 { 21 } } impl C for u8 {} } } w!(); pub fn a() -> i32 { use crate::xi::m24::m30::*; u8::tell() } }
    mod m24 { use crate::xi::m13::*;
    mod m28 { pub(crate) struct D {} pub use crate::xi::*; pub use crate::xi::m24::*; }
    pub mod m30 { pub use crate::xi::m24::m28::*; } }
    pub fn main() { println!("{}", m17::a()); }
}
mod xj {

    struct C;
    mod m13 { pub trait C { fn tell() -> i32 { 14 } } impl C for u8 {} }
    mod m17 { macro_rules! w { () => { trait C { fn tell() -> i32 { 21 } } impl C for u8 {} } } w!(); pub fn a() -> i32 { use crate::xj::m24::m30::*; u8::tell() } }
    mod m24 { use crate::xj::m13::*;
    mod m28 { pub(crate) struct D {} pub use crate::xj::*; pub use crate::xj::m24::*; }
    pub mod m30 { pub use crate::xj::m24::m28::*; } }
    pub fn main() { println!("{}", m17::a()); }
}
mod xk {

    use crate::xk::m24::m30::D as C;
    mod m13 { pub trait C { fn tell() -> i32 { 14 } } impl C for u8 {} }
    mod m17 { macro_rules! w { () => { trait C { fn tell() -> i32 { 21 } } impl C for u8 {} } } w!(); pub fn a() -> i32 { use crate::xk::m24::m30::*; u8::tell() } }
    mod m24 { use crate::xk::m13::*;
    mod m28 { pub(crate) struct D {} pub use crate::xk::m24::*; pub use crate::xk::*; }
    pub mod m30 { pub use crate::xk::m24::m28::*; } }
    pub fn main() { println!("{}", m17::a()); }
}
mod xm {

    use crate::xm::m24::m30::D as C;
    mod m13 { pub trait C { fn tell() -> i32 { 14 } } impl C for u8 {} }
    mod m17 {  trait C { fn tell() -> i32 { 21 } } impl C for u8 {}  pub fn a() -> i32 { use crate::xm::m24::m30::*; u8::tell() } }
    mod m24 { use crate::xm::m13::*;
    mod m28 { pub(crate) struct D {} pub use crate::xm::*; pub use crate::xm::m24::*; }
    pub mod m30 { pub use crate::xm::m24::m28::*; } }
    pub fn main() { println!("{}", m17::a()); }
}
mod xnq {

    #[derive(Clone)] struct D {} impl D { pub fn id() -> i32 { 1 } }
    use crate::xnq::m13::*;
    mod m4 { use crate::xnq::m9::*; pub(crate) use crate::xnq::*; }
    mod m9 { trait C { fn tell() -> i32 { 12 } } impl C for u8 {} pub(super) use crate::xnq::m13::*; }
    mod m13 { pub(crate) trait D { fn tell() -> i32 { 14 } } impl D for u8 {} pub mod m17 { pub use crate::xnq::m13::*; } }
    mod q { trait O { fn tell() -> i32 { 9 } } impl O for u8 {} pub fn a() -> i32 { use crate::xnq::m4::*; u8::tell() } }
    pub fn main() { println!("{}", q::a()); }
}
mod xo {
    #[derive(Clone)] struct D {} impl D { pub fn id() -> i32 { 1 } }
    mod m4 { pub fn who() -> i32 { 4 }
    pub fn ask_m4() {
    }
    }
    mod m9 { pub fn who() -> i32 { 9 }
    pub fn B() -> i32 { 10 }
    trait C { const TOLD: i32 = 12; fn told(&self) -> i32 { 12 } fn tell() -> i32 { 12 } } impl C for u8 {}
    pub(super) use crate::xo::m13::*;
    pub(super) use crate::xo::*;
    pub fn ask_m9() {
    }
    }
    mod m13 { pub fn who() -> i32 { 13 }
    pub(in crate) trait D { const TOLD: i32 = 14; fn told(&self) -> i32 { 14 } fn tell() -> i32 { 14 } } impl D for u8 {}
    pub(super) mod m17 { pub fn who() -> i32 { 17 }
    pub use crate::xo::m13::*;
    use crate::xo::m9::*;
    pub fn ask_m13_m17() {
    }
    }
    pub fn ask_m13() { self::m17::ask_m13_m17();
    }
    }
    pub fn ask() { self::m4::ask_m4(); self::m9::ask_m9(); self::m13::ask_m13();
        println!("35: {}", { let A = -2; { use crate::xo::m13::m17::*; u8::TOLD } });
    }
    pub fn main() {
        ask();
    }
}
mod xp {
    pub trait C { const TOLD: i32 = 1; fn told(&self) -> i32 { 1 } fn tell() -> i32 { 1 } } impl C for u8 {}
    mod m4 { pub fn who() -> i32 { 4 }
    macro_rules! w6 { () => { pub trait C { const TOLD: i32 = 5; fn told(&self) -> i32 { 5 } fn tell() -> i32 { 5 } } impl C for u8 {} } } w6!();
    pub use crate::xp::m10::m19::*;
    pub fn ask_m4() {
    }
    }
    pub mod m10 { pub fn who() -> i32 { 10 }
    pub fn g() -> i32 { 11 }
    mod m14 { pub fn who() -> i32 { 14 }
    pub fn ask_m10_m14() {
    }
    }
    pub mod m19 { pub fn who() -> i32 { 19 }
    pub use crate::xp::*;
    use crate::xp::m21::m26::*;
    pub fn ask_m10_m19() {
        println!("{}", 5u8.told());
    }
    }
    pub fn ask_m10() { self::m14::ask_m10_m14(); self::m19::ask_m10_m19();
    }
    }
    mod m21 { pub fn who() -> i32 { 21 }
    pub mod m26 { pub fn who() -> i32 { 26 }
    pub(in crate) use crate::xp::m4::*;
    pub fn ask_m21_m26() {
    }
    }
    pub fn ask_m21() { self::m26::ask_m21_m26();
    }
    }
    pub fn ask() { self::m4::ask_m4(); self::m10::ask_m10(); self::m21::ask_m21();
    }
    pub fn main() {
        ask();
    }
}
mod xr {

    mod m3 { pub(crate) mod B { } }
    mod m12 { pub mod f { #[derive(Clone)] pub struct B; impl B { pub fn id() -> i32 { 20 } } pub(crate) use crate::xr::m3::*; } }
    mod m23 { pub mod f { pub(crate) use crate::xr::m12::f::*; use crate::xr::m3::*; pub fn b() -> i32 { B::id() } } }
    struct B; impl B { fn id() -> i32 { 9 } }
    pub fn main() { println!("{}", { use crate::xr::m23::f::*; B::id() }); println!("{}", m23::f::b()); }
}
mod xt {

    mod m3 { pub(crate) struct B; }
    mod m12 { pub mod f { #[derive(Clone)] pub struct B; impl B { pub fn id() -> i32 { 20 } } pub(crate) use crate::xt::m3::*; } }
    mod m23 { pub mod f { use crate::xt::m3::*; pub(crate) use crate::xt::m12::f::*; pub fn b() -> i32 { B::id() } } }
    struct B; impl B { fn id() -> i32 { 9 } }
    pub fn main() { println!("{}", { use crate::xt::m23::f::*; B::id() }); println!("{}", m23::f::b()); }
}
mod xu {

    mod m3 { pub(crate) mod B { } }
    mod m12 { pub mod f { #[derive(Clone)] pub struct B; impl B { pub fn id() -> i32 { 20 } } pub(crate) use crate::xu::m3::*; } }
    mod m23 { pub mod f { use crate::xu::m3::*; pub(crate) use crate::xu::m12::f::*; pub fn b() -> i32 { B::id() } } }
    struct B; impl B { fn id() -> i32 { 9 } }
    pub fn main() { println!("{}", { use crate::xu::m23::f::*; B::id() }); println!("{}", m23::f::b()); }
}
mod wf {

    mod m3 { macro_rules! w { () => { pub trait C { fn tell() -> i32 { 6 } } impl C for u8 {} } } w!();
    pub mod a { use crate::wf::m13::*; pub fn a() -> i32 { use crate::wf::m27::*; u8::tell() } } }
    mod m13 { macro_rules! w { () => { struct C; } } w!(); pub use crate::wf::m3::*; use crate::wf::m27::g::*; }
    mod m27 { pub(crate) trait D { fn tell() -> i32 { 28 } } impl D for u8 {} pub mod g { pub trait C { fn tell() -> i32 { 36 } } impl C for u8 {} } }
    pub fn main() { println!("{}", m3::a::a()); }
}
mod wi {

    mod m3 { macro_rules! w { () => { pub trait C { fn tell() -> i32 { 6 } } impl C for u8 {} } } w!();
    pub mod a { use crate::wi::m13::*; pub fn a() -> i32 { use crate::wi::m27::*; u8::tell() } } }
    mod m13 { macro_rules! w { () => { struct C; } } w!(); use crate::wi::m27::g::*; pub use crate::wi::m3::*; }
    mod m27 { pub(crate) trait D { fn tell() -> i32 { 28 } } impl D for u8 {} pub mod g { pub trait C { fn tell() -> i32 { 36 } } impl C for u8 {} } }
    pub fn main() { println!("{}", m3::a::a()); }
}
mod xq {
    pub trait C { const TOLD: i32 = 1; fn told(&self) -> i32 { 1 } fn tell() -> i32 { 1 } } impl C for u8 {}
    mod m4 { pub fn who() -> i32 { 4 }
    macro_rules! w6 { () => { pub trait C { const TOLD: i32 = 5; fn told(&self) -> i32 { 5 } fn tell() -> i32 { 5 } } impl C for u8 {} } } w6!();
    pub use crate::xq::m10::m19::*;
    pub(in crate) use crate::xq::m21::m26::*;
    pub fn ask_m4() {
    }
    }
    pub mod m10 { pub fn who() -> i32 { 10 }
    pub fn g() -> i32 { 11 }
    mod m14 { pub fn who() -> i32 { 14 }
    pub fn ask_m10_m14() {
    }
    }
    pub mod m19 { pub fn who() -> i32 { 19 }
    pub use crate::xq::*;
    use crate::xq::m21::m26::*;
    pub fn ask_m10_m19() {
        println!("{}", 5u8.told());
    }
    }
    pub fn ask_m10() { self::m14::ask_m10_m14(); self::m19::ask_m10_m19();
    }
    }
    mod m21 { pub fn who() -> i32 { 21 }
    pub mod m26 { pub fn who() -> i32 { 26 }
    pub(in crate) use crate::xq::m4::*;
    pub fn ask_m21_m26() {
    }
    }
    pub fn ask_m21() { self::m26::ask_m21_m26();
    }
    }
    pub fn ask() { self::m4::ask_m4(); self::m10::ask_m10(); self::m21::ask_m21();
    }
    pub fn main() {
        ask();
    }
}
mod wo {

    macro_rules! w { () => { struct D; } } w!();
    pub use crate::wo::m6::*;
    pub mod m6 { pub(crate) trait D { fn tell() -> i32 { 7 } } impl D for u8 {} }
    mod m13 { pub mod g { pub use crate::wo::m27::*; } pub mod m25 { pub(crate) trait C { fn tell() -> i32 { 26 } } impl C for u8 {} } }
    mod m27 { pub use crate::wo::*; pub use crate::wo::m13::m25::*; pub mod m29 { pub(crate) use crate::wo::m13::g::*; pub(super) use crate::wo::m6::*; pub fn a() -> i32 { u8::tell() } } }
    pub fn main() { println!("{}", m27::m29::a()); }
}
mod wp {
    use crate::wp::m12::*;
    mod m4 { pub fn who() -> i32 { 4 }
    pub use crate::wp::m4::m6::*;
    pub mod m6 { pub fn who() -> i32 { 6 }
    macro_rules! w11 { () => { fn A() -> i32 { 10 } } } w11!();
    use crate::wp::m16::g as A;
    pub use crate::wp::*;
    pub fn ask_m4_m6() {
    }
    }
    pub fn ask_m4() { self::m6::ask_m4_m6();
        println!("{}", A());
    }
    }
    mod m12 { pub fn who() -> i32 { 12 }
    pub(super) fn A() -> i32 { 13 }
    pub fn ask_m12() {
    }
    }
    pub mod m16 { pub fn who() -> i32 { 16 }
    const g: i32 = 17;
    pub mod g { pub fn who() -> i32 { 20 }
    pub fn ask_m16_g() {
    }
    }
    pub fn ask_m16() { self::g::ask_m16_g();
    }
    }
    pub fn ask() { self::m4::ask_m4(); self::m12::ask_m12(); self::m16::ask_m16();
    }
    pub fn main() {
        ask();
    }
}
mod wr {
    pub struct Told<const N: i32>; impl<const N: i32> Told<N> { pub fn id() -> i32 { N } }
    pub mod m4 { pub fn who() -> i32 { 4 }
    trait C { const TOLD: i32 = 7; fn told(&self) -> i32 { 7 } fn tell() -> i32 { 7 } } impl C for u8 {}
    pub use crate::wr::m4::m8::*;
    pub(super) mod m8 { pub fn who() -> i32 { 8 }
    macro_rules! w11 { () => { pub trait C { const TOLD: i32 = 10; fn told(&self) -> i32 { 10 } fn tell() -> i32 { 10 } } impl C for u8 {} } } w11!();
    pub use crate::wr::m4::m13::*;
    pub fn ask_m4_m8() {
    }
    }
    pub mod m13 { pub fn who() -> i32 { 13 }
    pub trait C { const TOLD: i32 = 16; fn told(&self) -> i32 { 16 } fn tell() -> i32 { 16 } } impl C for u8 {}
    pub fn ask_m4_m13() {
    }
    }
    pub fn ask_m4() { self::m8::ask_m4_m8(); self::m13::ask_m4_m13();
    }
    }
    mod m18 { pub fn who() -> i32 { 18 }
    pub(super) mod m22 { pub fn who() -> i32 { 22 }
    pub use crate::wr::m4::m13::*;
    pub use crate::wr::m4::*;
    pub fn ask_m18_m22() {
        println!("{}", 5u8.told());
    }
    }
    pub fn ask_m18() { self::m22::ask_m18_m22();
    }
    }
    mod m28 { pub fn who() -> i32 { 28 }
    pub fn ask_m28() {
    }
    }
    pub fn ask() { self::m4::ask_m4(); self::m18::ask_m18(); self::m28::ask_m28();
    }
    pub fn main() {
        ask();
    }
}
fn main() {
    i2::main(); i3::main(); i4::main(); i5::main(); h1::main(); h2::main(); h3::main(); j1::main();
    k1::main(); k2::main(); k4::main(); k5::main(); k6::main(); k7::main(); k8::main(); v1::main();
    v3::main(); v4::main(); yf::main(); zc::main(); zf::main(); zl::main(); xa::main(); xb::main();
    xf::main(); xi::main(); xj::main(); xk::main(); xm::main(); xnq::main(); xo::main(); xp::main();
    xr::main(); xt::main(); xu::main(); wf::main(); wi::main(); xq::main(); wo::main(); wp::main();
    wr::main();
}
