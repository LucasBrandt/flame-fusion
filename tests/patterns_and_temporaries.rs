// What dev/fuzz patterns found: temporaries of conditions, names with `@`, loops that end early.
#![allow(warnings)]
use std::{cell::{Cell, RefCell}, fmt::Debug, panic, rc::Rc, sync::Mutex};
thread_local!(static N: Cell<i32> = Cell::new(0));
fn t(s: &str) { print!("{s};"); N.with(|n| { n.set(n.get() - 1); if n.get() == 0 { print!("!!"); panic!("tick") } }) }
fn show<T: Debug>(x: T) { print!("{x:?} "); t("") }
#[derive(Debug, PartialEq)] struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
#[derive(Debug, Clone, Copy, PartialEq)] struct P { x: i32, y: (i32, i32) }
#[derive(Debug, PartialEq)] struct S { n: i32, e: D, o: Option<D>, p: P, t: (i32, D) }
#[derive(Debug, PartialEq)] enum E { A, B(i32, D), C { x: i32, y: Option<D> }, F(Box<D>), G([i32; 3]) }
#[derive(Debug, Clone, Copy, PartialEq)] enum K { X, Y(i32), Z { a: i32, b: char } }
const FIVE: i32 = 5; const LOW: i32 = 2; const PX: K = K::Y(3);
fn d(n: i32) -> D { print!("+{n} "); D(n) }
fn mk(c: bool, n: i32) -> Option<D> { if c { Some(d(n)) } else { None } }
fn rs(c: bool, n: i32) -> Result<D, i32> { t("rs"); if c { Ok(d(n)) } else { Err(n) } }
fn ms(n: i32) -> S { S { n, e: D(n + 1), o: if n % 2 == 0 { Some(D(n + 2)) } else { None }, p: P { x: n % 7, y: (n % 5, n % 3) }, t: (n % 4, D(n + 3)) } }
fn me(n: i32) -> E { match n % 5 { 0 => E::A, 1 => E::B(n % 8, D(n)), 2 => E::C { x: n % 9, y: if n % 3 == 0 { None } else { Some(D(n + 1)) } }, 3 => E::F(Box::new(D(n))), _ => E::G([n % 4, n % 3, n % 5]) } }
fn mk_k(n: i32) -> K { match n % 3 { 0 => K::X, 1 => K::Y(n % 6), _ => K::Z { a: n % 5, b: (b'a' + (n % 5) as u8) as char } } }
impl D {
  fn val(&self) -> i32 { print!("v{} ", self.0); self.0 % 10 } fn opt(&self) -> Option<i32> { t("opt"); if self.0 % 3 == 0 { None } else { Some(self.0) } } fn me(&self) -> &D { self }
  fn oref(&self) -> Option<&D> { if self.0 % 3 == 0 { None } else { Some(self) } } fn list(&self) -> Vec<i32> { vec![self.0, self.0 + 1] } fn yes(&self) -> bool { print!("y{} ", self.0); self.0 % 2 == 0 } fn next(self) -> Option<D> { if self.0 % 4 == 0 { None } else { Some(d(self.0 + 1)) } }
}
struct W<'a>(&'a D, D); impl W<'_> { fn n(&self) -> i32 { print!("w{} ", self.1.0); self.0.0 + self.1.0 } }
fn two(a: &D, b: i32) -> i32 { print!("two{} ", a.0); a.0 + b }
fn f0() { let mut i60 = 0; 'l59: while let Some(y) = d(i60).opt() { break; continue 'l59;  } }
fn f1() { fn g() -> i32 {  let r96 = match () { x89 => { let mut i91 = 0; 'l90: while let Some(y) = d(i91).opt() { let x92 = Ok::<E, i32>(me(17)) else { break; }; break 'l90; } ;}}; d(1).0 + d(22).val() } show(g()); }
fn f2() { let mut v121: u8 = 50u8; let (x122 @ (0 | _)) = &mut v121 else { return; }; show(&x122); }
fn f3() { fn g() -> i32 { let mut v113: Option<S> = Some(ms(15)); if let (S { .. }, Some(K::X)) = (ms(13), None) { } else if true { let r125 = match &mut v113 { x123 => {}}; show(r125); } else { } d(39).0 + d(18).val() } show(g()); }
fn f4() { fn g() -> i32 { let mut v197: S = ms(15); let _ = v197 else { return 7; }; two(&d(7), d(4).val()) } show(g()); }
fn f5() {  'l58: for i59 in [d(35), d(5)] { break 'l58;  } }
fn f6() { let (x91 @ (_ | Some(_))) = d(11).next() else { return; }; t("end"); }
fn f7() { let S { e: x61, .. } = ms(22) else { match W(&d(24), d(8)).n() { z66 => { } } return; }; }
fn f8() { match () { x5 => { let r12 = match Some(vec![D(24),]) { Some(x6) if true => { d(3).list()[1] } ref mut x9 if false => { W(&d(33), d(29)).n() } _ => d(35).val() }; } } }
fn f9() { fn g() -> i32 {  match ms(29) { _ | S { .. } if matches!(d(39).me().opt(), Some(_)) => {} S { p: x118 @ (P { .. } | P { x: _, y: _ }), .. } if d(5).yes() => { } ref z123 => show(z123), } d(13).val() } show(g()); }
fn f10() { let mut v123: Option<&'static str> = Some("ab"); let x125 = v123 else { return; }; drop(x125); show(&v123); }
fn f11() { match (ms(5), Some(0)) { (S { o: x33 @ _, p, e: x34, n: 2..=6, t: ( _) }, Some(x35)) => { let _m = x34; for ( ref x) in [ d(19)].into_iter().enumerate() { } } _ => {} } }
fn f12() { let r23 = match me(18) { E::F(.., mut x15) if matches!(d(23).opt(), Some(_)) => { d(1).val() } _ => two(&d(31), d(21).val()) }; }
fn f13() { let mut c = 0; let mut v74: Result<S, i32> = Ok::<S, i32>(ms(18)); let r83 = match &v74 { _ => { c += 1; { d(25).val() } }}; show(r83); }
fn f14() { let mut i235 = vec![d(24)]; 'l234: while let Some(y) = i235.pop() { let m236 = RefCell::new(Some(D(11))); if matches!(d(16).me().opt(), Some(_)) { }  } }
fn f15() { match ms(16) { S { n: x31, o: Some(x32), .. } if x31 > 7 => { let _m = x32; let mut i34 = 0; 'l33: while let Some(y) = d(i34).opt() {} } S { .. } => {  } S { o: None, p, n: LOW, e: x39, t: x40 @ ( _) } => { }} }
fn all(name: &str, f: fn()) { for n in 0..25 { print!("{name} {n}: "); N.with(|x| x.set(n)); let r = panic::catch_unwind(f); let done = n > 0 && N.with(|x| x.replace(0)) > 0; println!("{}", if r.is_ok() { "ok" } else { "caught" }); if done { break; } } }
fn main() {
  panic::set_hook(Box::new(|_| {}));
  all("f0", f0);
  all("f1", f1);
  all("f2", f2);
  all("f3", f3);
  all("f4", f4);
  all("f5", f5);
  all("f6", f6);
  all("f7", f7);
  all("f8", f8);
  all("f9", f9);
  all("f10", f10);
  all("f11", f11);
  all("f12", f12);
  all("f13", f13);
  all("f14", f14);
  all("f15", f15);
}
