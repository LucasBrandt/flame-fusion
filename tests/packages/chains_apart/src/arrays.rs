// Arrays in conditions that may not fit, by the rules since 2024.
use std::panic::{catch_unwind, AssertUnwindSafe};
struct D(u32);
impl Drop for D { fn drop(&mut self) { print!("d{} ", self.0); } }
type A = [Option<D>; 4];
fn mk(c: i32) -> A { let o = |i: u32| if c >> i & 1 == 1 { Some(D(i)) } else { None }; [o(0), o(1), o(2), o(3)] }
fn a(c: i32) { if let [_, Some(a), ..] = mk(c) { print!("yes "); } else { print!("no "); } print!("end "); }
fn b(c: i32) { if let [_, Some(a), ..] = mk(c) { print!("yes "); return; } else { print!("no "); } print!("end "); }
fn c_(c: i32) { let [_, Some(a), ..] = mk(c) else { print!("no "); return; }; print!("end "); }
fn d(c: i32) { let mut n = 0; while let [_, Some(a), .., Some(b)] = mk(c + n) { print!("in "); n += 1; if n == 3 { break } } print!("end "); }
fn e(c: i32) { match mk(c) { [_, Some(a), ..] => print!("1 "), [.., Some(b), _] => { print!("2 "); return; } [Some(x), ..] => panic!(), _ => print!("no ") } print!("end "); }
fn f(c: i32) { let x = (mk(c), D(9)); if let ([_, Some(a), ..], _) = x { print!("yes "); return; } if let ([Some(a), ..], q) = x { print!("more "); } print!("end "); }
fn g(c: i32) { if let ([_, Some(a), ..], true) = (mk(c), c > 7) && let [.., Some(z), _] = mk(c + 1) { print!("yes "); } else { print!("no "); } print!("end "); }
struct S { a: A, b: D }
fn h(c: i32) { let f = |s: S| { if c < 5 { let [_, a, ..] = s.a; return; } if c < 9 { let S { a: [.., a], b } = s; print!("b "); return } print!("cl "); }; f(S { a: mk(c), b: D(7) }); print!("end "); }
fn i(c: i32) -> Option<u32> { let x = mk(c); if c == 15 { let [a, ..] = x; let v = a?; print!("v "); return Some(v.0); } let y = (c % 3 == 0).then_some(1)?; if y == c { let [.., q] = x; q?; } print!("end "); None }
fn j(c: i32) { let mut x = mk(c); for i in 0..4 { if i == c { let [_, a, ..] = x; print!("new "); x = mk(15); continue; } if i + 4 == c { let [q @ .., _] = x; x = mk(7); } print!("{i} "); } print!("end "); }
fn run(name: &str, f: fn(i32)) { for c in 0..16 { print!("{name}{c}: "); if catch_unwind(AssertUnwindSafe(|| f(c))).is_err() { print!("caught"); } println!(); } }
pub fn main() { std::panic::set_hook(Box::new(|_| {})); run("a", a); run("b", b); run("c", c_); run("d", d); run("e", e); run("f", f); run("g", g); run("h", h); run("i", |c| { i(c); }); run("j", j); }
