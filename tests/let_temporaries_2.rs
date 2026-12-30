// The same with `ref`, let-else, loops and arrays: nothing is dropped twice, and nothing is forgotten.
#![allow(warnings)]
thread_local!(static N: std::cell::Cell<i32> = std::cell::Cell::new(0));
fn tick() { N.with(|n| { n.set(n.get() - 1); if n.get() == 0 { print!("!! "); panic!("tick") } }) }
#[derive(Debug)] struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); if !std::thread::panicking() { tick() } } } fn d(n: i32) -> D { tick(); print!("+{n} "); D(n) }
struct P { a: D, b: D } struct R<'a> { r: &'a D, o: D }
fn one(d: &D) -> D { D(d.0 + 100) } fn some(d: &D) -> Option<(D, D)> { Some((one(d), D(d.0 + 200))) }
fn f1() { let v = &d(1); let w = R { r: &d(2), o: one(&d(3)) }; let ref z = one(&d(4)); tick(); }
fn f2() { let Some((a, b)) = some(&d(1)) else { return }; let (x, y) = some(&d(2)).unwrap(); let q @ D(_) = one(&d(3)); tick(); }
fn f3() { if let Some((a, _)) = some(&d(1)) { tick(); } while let Some((a, b)) = some(&d(2)) { tick(); break; } match some(&d(3)) { Some((_, b)) => tick(), None => {} } }
fn f4() { let mut v = vec![]; for i in 0..2 { let x = one(&d(i)); let x = (one(&x), x); v.push(x); let k = one(&d(9)); } tick(); }
fn f5() { let _a = one(&d(1)); let _ = one(&d(2)); let _b; _b = one(&d(3)); let P { a, b: _ } = P { a: one(&d(4)), b: one(&d(5)) }; tick(); }
fn f6() -> D { let x = { let y = one(&d(1)); one(&y) }; let f = |k: &D| { let z = one(&d(2)); let w = one(&one(k)); w }; let r = f(&x); r }
fn f7() { let x = one(&d(1)); let x = one(&d(2)); let x = R { r: &x, o: one(&d(3)) }; let a = [one(&d(4)), one(&d(5))]; let [m, ..] = a; tick(); }
fn f8() { let mut o = Some(one(&d(1))); let t = o.take().map(|x| (one(&d(2)), x)); let u = o.insert(one(&d(3))); let s = std::mem::replace(u, one(&d(4))); tick(); }
fn all(name: &str, f: fn()) { for n in 1..60 { print!("{name} {n}: "); N.with(|x| x.set(n)); print!("{}", if std::panic::catch_unwind(f).is_ok() { "ok" } else { "caught" }); let done = N.with(|x| x.replace(0)) > 0; println!(); if done { break; } } }
fn main() { std::panic::set_hook(Box::new(|_| {}));
  all("f1", f1); all("f2", f2); all("f3", f3); all("f4", f4); all("f5", f5); all("f6", || { f6(); }); all("f7", f7); all("f8", f8); }
