#![allow(warnings)]
use std::{future::Future, pin::pin, task::{Context, Poll, Waker}};
// What an async closure has taken along is still there when it makes its future, however much of it the future will use up: nothing of that
// is empty (see src/leaks.rs, which only looks in programs with an unsafe block).
struct D(&'static str);
impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
struct S { a: i32, b: D, c: D }
fn s() -> S { S { a: 1, b: D("b"), c: D("c") } }
fn on<F: Future>(f: F) -> F::Output { let mut f = pin!(f); loop { if let Poll::Ready(x) = f.as_mut().poll(&mut Context::from_waker(Waker::noop())) { return x } } }
fn dares() { let x = 1; let p = &raw const x; unsafe { print!("{} ", *p); } }
fn one() { let mut s = s(); let c = async move || { s.a = 2; drop(s.b); }; s.c.0 = "C"; let f = c(); print!("made "); on(f); print!("on "); }
fn two() { let mut s = s(); let c = move || { s.a = 2; drop(s.b); }; s.c.0 = "C"; c(); print!("on "); }
fn three() { let mut s = s(); let c = async move { s.a = 2; drop(s.b); }; on(c); print!("on "); }
fn four() { let mut s = s(); let c = async || { drop(s.b); }; let f = c(); print!("made "); drop(f); print!("on "); }
fn five() { let mut s = s(); let c = async || { drop(s.b); }; drop(c); print!("on "); }
fn six() { let mut s = s(); let c = move || { drop(s.b); }; drop(c); print!("on "); }
fn seven() { let mut s = s(); let c = async move { drop(s.b); }; drop(c); print!("on "); }
fn eight() { let mut s = s(); let c = async move |t: S| { drop(s.b); drop(t.c); }; let f = c(crate::s()); print!("made "); on(f); print!("on "); }
fn nine() { let s = Some((D("x"), D("y"))); let c = async move || { if let Some((_x, _)) = s { print!("in "); } }; on(c()); print!("on "); }
fn ten() { let s = s(); let c = move || move || drop(s.b); let f = c(); print!("made "); f(); print!("on "); }
fn main() { dares(); println!(); one(); println!(); two(); println!(); three(); println!(); four(); println!(); five(); println!(); six(); println!(); seven(); println!(); eight(); println!(); nine(); println!(); ten(); println!(); }
