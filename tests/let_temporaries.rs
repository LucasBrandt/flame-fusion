// Temporaries of a `let` go before what it has made, if dropping one of them panics.
#![allow(warnings)]
thread_local!(static N: std::cell::Cell<i32> = std::cell::Cell::new(0));
fn tick() { N.with(|n| { n.set(n.get() - 1); if n.get() == 0 { print!("!! "); panic!("tick") } }) }
#[derive(Debug)] struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); if !std::thread::panicking() { tick() } } } fn d(n: i32) -> D { tick(); print!("+{n} "); D(n) }
struct P { a: D, b: D } struct T(D, D);
fn sel(p: P) -> D { p.a } fn one(d: &D) -> D { D(d.0 + 100) } fn eat(p: P) {}
fn f1() { let v = P { b: sel(P { b: d(9), ..P { a: d(10), b: d(11) } }), ..P { b: d(12), a: d(13) } }; tick(); }
fn f2() { let v = P { b: d(9), ..P { a: d(10), b: d(11) } }; tick(); }
fn f3() { let v = (one(&d(1)), one(&d(2))); tick(); }
fn f4() { let v = one(&one(&d(1))); let w = [one(&d(3)), one(&d(4))]; tick(); }
fn f5() { let v; v = P { b: d(9), ..P { a: d(10), b: one(&d(11)) } }; let mut w = d(3); w = one(&d(4)); tick(); }
fn f6() { eat(P { b: d(9), ..P { a: d(10), b: d(11) } }); let x = Some(one(&d(1))).filter(|x| one(x).0 > 3); tick(); }
fn f7() { let T(a, _) = T(d(1), d(2)); let P { a: ref x, .. } = P { a: d(3), b: d(4) }; let (y, _) = (one(&d(5)), d(6)); let _ = (d(7), one(&d(8))); tick(); }
fn f8() -> P { let q = d(0); P { a: one(&d(1)), ..P { b: one(&d(2)), a: one(&d(3)) } } }
fn f9() { let v = { let z = d(1); one(&one(&z)) }; let w = if one(&d(2)).0 > 1 { one(&d(3)) } else { d(4) }; let u = match one(&d(5)) { D(n) if n > 200 => d(6), ref o => one(o) }; tick(); }
fn f10() { let v = vec![one(&d(1)), one(&d(2))]; let c = { let k = d(5); move || one(&one(&k)) }; let r = c(); let s = P { a: c(), ..P { a: c(), b: c() } }; tick(); }
fn all(name: &str, f: fn()) { for n in 1..60 { print!("{name} {n}: "); N.with(|x| x.set(n)); print!("{}", if std::panic::catch_unwind(f).is_ok() { "ok" } else { "caught" }); let done = N.with(|x| x.replace(0)) > 0; println!(); if done { break; } } }
fn main() { std::panic::set_hook(Box::new(|_| {}));
  all("f1", f1); all("f2", f2); all("f3", f3); all("f4", f4); all("f5", f5); all("f6", f6); all("f7", f7); all("f8", || { f8(); }); all("f9", f9); all("f10", f10); }
