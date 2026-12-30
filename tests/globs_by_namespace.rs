#[derive(Debug)] enum E1 { V(u16), W { a: u8 } }
#[derive(Debug)] enum E2 { V(u32), W(u8) }
mod _0 { const V: () = (); pub(super) use super::E1::*; }
use _0::*;
mod _1 { struct V {} pub(super) use super::E2::*; }
use _1::*;
fn f(x: E1) -> u16 { match x { V { 0: n @ ..=9 } => n, V { 0: n } => n + 100, E1::W { a } => a as u16 } }
fn g(x: E2) -> u32 { match x { V(n @ ..=9) => n, V(n) => n + 100, E2::W(n) => n as u32 } }
fn main() { println!("{} {} {}", f(E1::V(3)), f(E1::V(30)), f(E1::W { a: 1 })); println!("{} {} {}", g(E2::V(4)), g(E2::V(40)), g(E2::W(2))); println!("{:?} {:?}", V(1u32), V { 0: 2u16 }); }
