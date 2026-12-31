// Types, values and macros of one name, each found where it is; traits in scope or hidden; variables under imports in blocks.
#![allow(dead_code, unused_imports, unused_macros, non_snake_case, non_local_definitions)]
mod a10 {
    mod a { mod core { pub mod mem { pub fn size_of<T>() -> usize { 77 } } } pub fn h() -> usize { core::mem::size_of::<u8>() } }
    use a::*;
    pub fn main() { println!("{} {}", core::mem::size_of::<u8>(), h()) }
}
mod a11 {
    mod a { pub mod core { pub mod mem { pub fn size_of<T>() -> usize { 77 } } } pub fn h() -> usize { core::mem::size_of::<u8>() } }
    use a::*;
    pub fn main() { println!("{} {}", core::mem::size_of::<u8>(), h()) }
}
mod a20 {
    mod a { const A: i32 = 1; pub fn g() -> i32 { A } }
    use a::*;
    pub fn main() { match 7 { A => println!("bound {}", A) } println!("{}", g()) }
}
mod a21 {
    mod a { pub const A: i32 = 1; }
    use a::*;
    pub fn main() { match 7 { A => println!("bound {}", A), _ => println!("other") } }
}
mod a27 {
    mod t { pub trait Tr { fn m(&self) -> i32 { 1 } } impl<T> Tr for T {} }
    mod u { pub trait Ur { fn m(&self) -> i32 { 2 } } impl<T> Ur for &T {} }
    mod a { pub use crate::a27::t::Tr as _; }
    use a::*; use u::Ur;
    pub fn main() { println!("{}", 5u8.m()) }
}
mod b01 {
    mod t { pub trait Tr { fn m(&self) -> i32 { 1 } } impl Tr for u8 {} }
    mod u { pub trait Ur { fn m(&self) -> i32 { 2 } } impl Ur for u8 {} }
    mod a { pub use super::t::*; struct Tr; }
    use a::*; use u::Ur;
    pub fn main() { println!("{}", 5u8.m()) }
}
mod b02 {
    mod t { pub trait Tr { fn m(&self) -> i32 { 1 } } impl Tr for u8 {} }
    mod u { pub trait Ur { fn m(&self) -> i32 { 2 } } impl Ur for u8 {} }
    use t::*; use u::Ur; struct Tr {}
    pub fn main() { println!("{}", 5u8.m()) }
}
mod b03 {
    mod t { pub trait Tr { fn m(&self) -> i32 { 1 } } impl Tr for u8 {} }
    mod u { pub trait Ur { fn m(&self) -> i32 { 2 } } impl Ur for u8 {} }
    mod a { mod b { pub(super) use crate::b03::t::Tr; pub fn h() {} } pub use b::*; pub fn g() -> i32 { 5u8.m() } }
    use a::*; use u::Ur;
    pub fn main() { h(); println!("{} {}", 5u8.m(), g()) }
}
mod b04 {
    mod t { pub trait Tr { fn m(&self) -> i32 { 1 } } impl Tr for u8 {} }
    mod u { pub trait Ur { fn m(&self) -> i32 { 2 } } impl Ur for u8 {} }
    mod a { use crate::b04::t::Tr as _; pub fn g() -> i32 { 5u8.m() } }
    use a::*; use u::Ur;
    pub fn main() { println!("{} {}", 5u8.m(), g()) }
}
mod b05 {
    mod t { pub trait Tr { fn m(&self) -> i32 { 1 } } impl Tr for u8 {} }
    mod u { pub trait Tr { fn m(&self) -> i32 { 2 } } impl Tr for u8 {} }
    use t::*; use u::*;
    pub fn main() { println!("{}", 5u8.m()) }
}
mod b07 {
    mod t { pub trait Tr { fn m(&self) -> i32 { 1 } } impl Tr for u8 {} }
    mod u { pub trait Ur { fn m(&self) -> i32 { 2 } } impl Ur for u8 {} }
    mod a { pub mod b { pub(super) trait Tr { fn m(&self) -> i32 { 3 } } impl Tr for u8 {} pub fn h() {} } pub fn g() -> i32 { use b::*; 5u8.m() } }
    use a::b::*; use u::Ur;
    pub fn main() { h(); println!("{} {}", 5u8.m(), a::g()) }
}
mod b20 {
    
    pub fn main() { let S = 1; { struct S {} println!("{}", S) } }
}
mod b21 {
    mod a { pub fn f() -> i32 { 7 } }
    pub fn main() { let f = || 1; println!("{}", f()); { use a::*; println!("{}", f()) } }
}
mod b22 {
    mod a { pub fn f() -> i32 { 7 } }
    pub fn main() { let f = || 1; println!("{}", f()); { use a::f; println!("{}", f()) } }
}
mod b23 {
    mod a { fn f() -> i32 { 7 } pub fn g() {} }
    pub fn main() { let f = || 1; println!("{}", f()); { use a::*; g(); println!("{}", f()) } }
}
mod b24 {
    mod a { pub mod f { pub fn x() -> i32 { 8 } } }
    pub fn main() { let f = || 1; println!("{}", f()); { use a::f; println!("{} {}", f(), f::x()) } }
}
mod b25 {
    use a::*;
    mod a { pub fn f() -> i32 { 7 } }
    pub fn main() { let f = || 1; { println!("{}", f()); } }
}
mod b30 {
    mod a { pub fn String() -> i32 { 1 } }
    use a::*;
    pub fn main() { let s: String = String::from("x"); println!("{s} {}", String()) }
}
mod b31 {
    fn String() -> i32 { 1 }
    pub fn main() { let s: String = String::from("x"); println!("{s} {}", String()) }
}
mod b32 {
    struct A { x: i32 }
    pub fn main() { fn A() -> i32 { 1 } let a: A = A { x: 2 }; println!("{} {}", a.x, A()) }
}
mod b33 {
    mod a { use std::cell::Cell; pub use E::*; pub enum E { Cell(u8), B } pub fn g() -> u8 { Cell::new(4).get() } }
    pub fn main() { use a::*; match Cell(5) { Cell(x) => println!("{x} {}", g()), B => {} } }
}
mod b34 {
    use std::cell::Cell; use E::*; enum E { Cell(u8), B }
    pub fn main() { match Cell(5) { Cell(x) => println!("{x} {}", Cell::new(4u8).get()), B => {} } }
}
mod b35 {
    mod a { use std::mem::swap; pub fn g() { let (mut a, mut b) = (1, 2); swap(&mut a, &mut b); println!("{a}{b}") } }
    fn swap() -> i32 { 9 }
    pub fn main() { use a::*; g(); println!("{}", swap()) }
}
mod b36 {
    mod a { use std::mem::swap; pub fn g() { let (mut a, mut b) = (1, 2); swap(&mut a, &mut b); println!("{a}{b}") } }
    use a::*; use std::mem::*;
    pub fn main() { g(); let (mut a, mut b) = (1, 2); swap(&mut a, &mut b); println!("{a}{b}") }
}
mod b37 {
    mod a { use std::collections::HashMap; pub fn g() -> usize { HashMap::<u8, u8>::new().len() } }
    struct HashMap; impl HashMap { fn new() -> i32 { 3 } }
    pub fn main() { use a::*; println!("{} {}", HashMap::new(), g()) }
}
mod b40 {
    mod a { pub enum E { V(u8) } pub fn V(x: u8) -> u8 { x + 1 } pub use E::*; }
    use a::*;
    pub fn main() { println!("{}", V(1)); let E::V(x) = E::V(3); println!("{x}") }
}
mod b43 {
    mod a { const N: i32 = 5; pub static M: i32 = N + 1; pub fn g() -> i32 { N } }
    const N: i32 = 1;
    pub fn main() { use a::*; println!("{} {} {} {:?}", N, M, g(), [0u8; N as usize]); match 1 { N => println!("one"), _ => println!("not") } }
}
mod b44 {
    mod a { type T = u8; pub fn g() -> T { T::MAX } }
    type T = i16;
    pub fn main() { use a::*; println!("{} {}", T::MAX, g()) }
}
mod b45 {
    mod a { mod b { pub const X: i32 = 2; } pub use b::*; }
    mod c { const X: i32 = 3; pub fn y() -> i32 { X } }
    use a::*; use c::*;
    pub fn main() { println!("{} {}", X, y()) }
}
mod b46 {
    mod a { pub mod f { pub fn x() -> i32 { 1 } } }
    mod b { pub fn f() -> i32 { 2 } mod f { pub fn x() -> i32 { 3 } } pub fn g() -> i32 { f::x() } }
    use a::*; use b::*;
    pub fn main() { println!("{} {} {}", f(), f::x(), g()) }
}
mod nd05 {
    mod t { pub trait Show { fn show(&self) -> String { "t".into() } } impl<T> Show for T {} }
    mod u { pub trait Show { fn show(&self) -> String { "u".into() } } impl<T> Show for T {} }
    mod p { pub mod prelude { pub use crate::nd05::t::Show as _; } pub mod other { use crate::nd05::u::Show; pub fn s() -> String { 1.show() } } }
    use crate::nd05::p::prelude::*; use crate::nd05::p::other::*;
    pub fn main() { println!("{} {}", 1.show(), s()) }
}
mod nd06 {
    mod t { pub trait A { fn m(&self) -> i32 { 1 } } impl A for u8 {} pub trait B { fn m(&self) -> i32 { 2 } } impl B for u8 {} }
    mod x { pub use crate::nd06::t::A as N; } mod y { pub use crate::nd06::t::B as N; }
    mod q { pub use crate::nd06::x::*; pub use crate::nd06::y::*; }
    mod r { pub use crate::nd06::y::*; pub use crate::nd06::x::*; }
    mod v { use crate::nd06::q::*; pub fn f() -> i32 { 1u8.m() } } mod w { use crate::nd06::r::*; pub fn f() -> i32 { 1u8.m() } }
    pub fn main() { println!("{} {}", v::f(), w::f()) }
}
mod nd07 {
    mod t { pub trait A { fn m(&self) -> i32 { 1 } } impl A for u8 {} pub trait B { fn m(&self) -> i32 { 2 } } impl B for u8 {} }
    mod z { use crate::nd07::t::*; pub use crate::nd07::t::A; pub use crate::nd07::t::B as A2; }
    mod v { use crate::nd07::z::A; pub fn f() -> i32 { 1u8.m() } } mod w { use crate::nd07::t::B; fn _x() { use crate::nd07::t::A; } pub fn f() -> i32 { 1u8.m() } }
    pub fn main() { println!("{} {}", v::f(), w::f()) }
}
fn main() {
    a10::main(); a11::main(); a20::main(); a21::main(); a27::main(); b01::main(); b02::main(); b03::main();
    b04::main(); b05::main(); b07::main(); b20::main(); b21::main(); b22::main(); b23::main(); b24::main();
    b25::main(); b30::main(); b31::main(); b32::main(); b33::main(); b34::main(); b35::main(); b36::main();
    b37::main(); b40::main(); b43::main(); b44::main(); b45::main(); b46::main(); nd05::main(); nd06::main();
    nd07::main();
}
