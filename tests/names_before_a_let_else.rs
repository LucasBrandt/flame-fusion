// A panic before a let-else whose variable is called like one of a pattern that did not fit.
use std::panic;
struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
struct S { n: i32, e: D, t: D }
fn ms(n: i32) -> S { S { n, e: D(n + 1), t: D(n + 3) } }
fn boom() { panic!() }
fn a() { let r = match ms(12) { S { ref e, n: 0, .. } => 1, _ => 2 }; boom(); let S { mut e, n: 3, .. } = ms(16) else { return; }; }
fn b() { let r = match ms(12) { S { ref e, n: 0, .. } => 1, _ => 2 }; boom(); let (_, S { mut e, .. }) = (1, ms(16)) else { return; }; }
fn c() { let r = match ms(12) { S { ref e, n: 0 | 2, .. } => 1, _ => 2 }; boom(); let e = D(5); boom(); }
fn d() { let r = match ms(12) { S { ref e, t, n: 0 } => 1, _ => 2 }; boom(); let e = D(5); boom(); }
fn e() { let r = match ms(12) { S { ref e, t: ref o, n: 0 | 2 } if o.0 == 1 => 1, _ => 2 }; boom(); let e = D(5); boom(); }
fn f() { let r = match ms(12) { S { ref e, n: 0, .. } => 1, _ => 2 }; boom(); let e = D(5); let _m = e; boom(); }
fn g() { let r = match ms(12) { S { ref e, n: 0, .. } => 1, _ => 2 }; boom(); let S { mut e, .. } = ms(16); let _m = e; boom(); }
fn h() { let r = match ms(12) { S { e, n: 0, .. } => 1, _ => 2 }; boom(); let e = D(5); boom(); }
fn i() { let r = match ms(12) { S { ref mut e, n: 0, .. } => 1, _ => 2 }; boom(); let (_, S { e, n: 3..=10, .. }) = (1, ms(16)) else { return; }; let _m = e; }
fn main() { panic::set_hook(Box::new(|_| {})); for g in [a, b, c, d, e, f, g, h, i] { let r = panic::catch_unwind(g); println!("{}", r.is_err()); } }
