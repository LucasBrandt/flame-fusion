// Constants made of constants, and one that says where it is.
use std::cell::Cell; use std::pin::Pin; use std::panic::Location; use std::task::{RawWaker, RawWakerVTable, Waker, Poll};
struct Tab { f: fn(i32) -> i32 }
fn twice(x: i32) -> i32 { x * 2 }
static OUTER: &Tab = &TAB; static TAB: Tab = Tab { f: twice };
const LAST: i32 = MID + 1; const MID: i32 = FIRST * 2; const FIRST: i32 = 4;
fn local() -> i32 { const A: i32 = B + 1; const B: i32 = 2; static R: &i32 = &A; *R + A }
fn vt() -> bool { const V: RawWakerVTable = RawWakerVTable::new(|_| RawWaker::new(std::ptr::null(), &V), |_| {}, |_| {}, |_| {}); const W: Waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &V)) }; W.will_wake(&W) }
fn pin() -> usize { const P: &'static usize = &5; const Q: Pin<&'static usize> = Pin::new(P); const R: &'static usize = Q.get_ref(); *R }
fn loc() -> (u32, u32, bool) { const L: &Location<'static> = Location::caller(); (L.line(), L.column(), L.file().ends_with("const_places.rs")) }
const HERE: &Location = Location::caller();
fn arr() -> usize { const E: &[Option<i32>] = &[None; N]; const N: usize = 3; E.len() }
fn main() {
    println!("{} {} {}", (OUTER.f)(4), LAST, local()); println!("{}", pin()); println!("{:?} {}", loc(), HERE.line()); println!("{}", arr());
    println!("{}", vt());
}
