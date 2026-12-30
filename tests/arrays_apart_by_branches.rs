use std::panic::{catch_unwind, AssertUnwindSafe};
struct D(u32);
impl Drop for D { fn drop(&mut self) { print!("d{} ", self.0); } }
struct S { f: [D; 3], g: [D; 3], n: D }
struct T([D; 3], D);
enum E { A([D; 3], u8), B }
fn mk() -> [D; 4] { [D(0), D(1), D(2), D(3)] }
fn mk3(n: u32) -> [D; 3] { [D(n), D(n + 1), D(n + 2)] }
fn mks() -> S { S { f: mk3(10), g: mk3(20), n: D(30) } }
fn no() -> bool { std::hint::black_box(false) }
fn a(c: i32) { let x = mk(); if c == 1 { let [_, a, ..] = x; print!("a{} ", a.0); return; } if c == 2 { let [.., a, _] = x; print!("a{} ", a.0); return; } print!("end "); }
fn b(c: i32) { let x = mk(); if c == 1 { let [_, a, ..] = x; return; } if c == 2 { let [.., a, _] = x; } print!("end "); }
fn c_(c: i32) { let x = mk(); if c == 1 { let [_, a, ..] = x; return; } if c == 2 { drop(x); } print!("end "); }
fn d(c: i32) { let x = mk(); if c == 1 { let [_, a, ..] = x; return; } if c == 2 { return; } if c == 3 { drop(x); return; } print!("end "); }
fn e(c: i32) { for i in 0..3 { let x = mk(); if c == i { let [_, a, ..] = x; continue; } if c == i + 3 { let [.., a, _] = x; continue; } if c == i + 6 { break; } if c == i + 9 { let [a, ..] = x; break; } print!("end "); } }
fn f(c: i32) { let mut i = 0; while i < 3 { i += 1; let x = mk(); if c == i { let [_, a, ..] = x; continue; } if c == i + 3 { continue; } if c == i + 6 { return; } if c == i + 9 { let [a, ..] = x; return; } print!("end "); } print!("done "); }
fn g(c: i32) -> Option<D> { let x = mk(); if c == 1 { let [_, a, ..] = x; return Some(a); } if c == 2 { let [.., a, _] = x; return Some(a); } let r: Option<D> = if c == 3 { None } else { Some(D(9)) }; let y = r?; print!("end "); Some(y) }
fn h(c: i32) { let s = mks(); if c == 1 { let [_, a, _] = s.f; return; } if c == 2 { let [.., a] = s.g; return; } if c == 3 { drop(s.n); return; } if c == 4 { drop(s.f); } print!("end "); }
fn i(c: i32) { let s = mks(); if c == 1 { let S { f: [_, a, _], .. } = s; return; } if c == 2 { let S { g: [.., a], .. } = s; } print!("end "); }
fn j(c: i32) { let mut x = mk(); if c == 1 { let [_, a, ..] = x; x = mk(); print!("new "); return; } if c == 2 { let [.., a] = x; return; } x = mk(); print!("end "); }
fn k(c: i32) { let mut x = mk(); for i in 0..3 { if c == i { let [_, a, ..] = x; } else if c == i + 3 { return; } x = mk(); print!("| "); } print!("end "); }
fn l(c: i32) { let x = mk(); 'a: { if c == 1 { let [_, a, ..] = x; break 'a; } if c == 2 { let [.., a, _] = x; return; } print!("in "); } print!("end "); }
fn m(c: i32) { let x = mk(); match c { 1 => { let [_, a, ..] = x; return; } 2 => { let [.., a, _] = x; return; } 3 => return, _ => {} } print!("end "); }
fn n(c: i32) { let x = mk(); if c == 1 { let [_, a, ..] = x; if no() { return; } panic!("x"); } if c == 2 { let [.., a, _] = x; panic!("y"); } if c == 3 { panic!("z"); } print!("end "); }
fn o(x: [D; 4], c: i32) { if c == 1 { let [_, a, ..] = x; return; } if c == 2 { let [.., a, _] = x; return; } if c == 3 { return; } print!("end "); }
fn p(c: i32) { let x = mk(); let y = mk3(50); if c == 1 { let ([_, a, ..], [.., b]) = (x, y); return; } if c == 2 { let [.., a, _] = x; return; } if c == 3 { let [b, ..] = y; return; } print!("end "); }
fn q(c: i32) { let x = [mk3(1), mk3(4), mk3(7)]; if c == 1 { let [[_, a, _], ..] = x; return; } if c == 2 { let [_, b, _] = x; return; } if c == 3 { let [.., [b, ..]] = x; return; } if c == 4 { return; } print!("end "); }
fn r(c: i32) { let x = T(mk3(1), D(9)); if c == 1 { let T([_, a, _], _) = x; return; } if c == 2 { let T([a, ..], b) = x; return; } if c == 3 { return; } print!("end "); }
fn s(c: i32) { let x = E::A(mk3(1), 1); if c == 1 { if let E::A([_, a, _], _) = x { return; } } if c == 2 { if let E::A([a, ..], _) = x {} } if c == 3 { return; } if c == 4 { let y = E::B; if let E::A(..) = y {} } print!("end "); }
fn t(c: i32) { let x = Some(mk()); if c == 1 { if let Some([_, a, ..]) = x { return; } } if c == 2 { let Some([.., a]) = x else { return }; return; } if c == 3 { return; } print!("end "); }
fn u(c: i32) { let x = mk(); let y = D(70); let z = |v: D| print!("z{} ", v.0); if c == 1 { let [_, a, ..] = x; z(a); return; } if c == 2 { let [.., a, _] = x; z(a); return; } let w = move || { let [_, b, ..] = x; print!("w{} ", b.0); }; if c == 3 { w(); return; } if c == 4 { return; } print!("end "); }
fn v(c: i32) { let x = mk(); let w = move || { if c == 1 { let [_, b, ..] = x; return; } if c == 2 { let [b, ..] = x; return; } if c == 3 { return; } print!("in "); }; w(); print!("end "); }
fn w(c: i32) { match mk() { [_, a, ..] if c == 1 => print!("a "), [.., a, _] if c == 2 => return, [a, ..] if c == 3 => print!("a "), _ if c == 4 => print!("w "), _ => return } print!("end "); }
fn x(c: i32) { let x = mk(); let y = if c == 1 { let [_, a, ..] = x; return } else if c == 2 { let [a, ..] = x; 1 } else { 2 }; print!("end{y} "); }
fn y(c: i32) -> u32 { let x = mk(); let n = if c == 1 { let [_, a, ..] = x; return 1 } else { 5 }; if c == 2 { return 3 } if c == 3 { let y = x; print!("moved "); return 4 } n }
fn z(c: i32) { let x = mk(); loop { if c == 1 { let [_, a, ..] = x; break; } if c == 2 { let [a, ..] = x; return; } if c == 3 { return; } if c == 4 { break; } print!("loop "); return; } print!("end "); }
fn run(name: &str, f: fn(i32)) { for c in 0..12 { print!("{name}{c}: "); if catch_unwind(AssertUnwindSafe(|| f(c))).is_err() { print!("caught"); } println!(); } }
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    run("a", a); run("b", b); run("c", c_); run("d", d); run("e", e); run("f", f); run("g", |c| { g(c); }); run("h", h); run("i", i); run("j", j); run("k", k); run("l", l); run("m", m); run("n", n);
    run("o", |c| o(mk(), c)); run("p", p); run("q", q); run("r", r); run("s", s); run("t", t); run("u", u); run("v", v); run("w", w); run("x", x); run("y", |c| { y(c); }); run("z", z);
}
