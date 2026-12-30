use std::panic::{catch_unwind, AssertUnwindSafe};
struct D(u32);
impl Drop for D { fn drop(&mut self) { print!("d{} ", self.0); } }
fn mk() -> [D; 4] { [D(0), D(1), D(2), D(3)] }
enum E { A([D; 4]), B { x: [D; 4], y: D }, C }
struct T([D; 4], D);
fn e_(k: i32) -> E { match k { 0 => E::A(mk()), 1 => E::B { x: mk(), y: D(8) }, _ => E::C } }
fn a(c: i32) { let x = e_(c % 3); if c < 3 { if let E::A([_, a, ..]) = x { print!("A "); return; } } else if c < 6 { match x { E::B { x: [a, ..], .. } => { print!("B "); return; } E::A([.., b]) if c == 3 => print!("A2 "), _ => print!("other ") } } print!("end "); }
fn b(c: i32) { let t = T(mk(), D(9)); let u = (1, mk()); if c == 1 { let T([_, a, ..], _) = t; return; } if c == 2 { let (_, [.., b]) = u; panic!("x"); } if c == 3 { let T(q, w) = t; return; } if c == 4 { let v = u.1; return; } print!("end "); }
fn c_(c: i32) { let mut xs = [mk(), [D(4), D(5), D(6), D(7)]]; if c == 1 { let [[_, a, ..], _] = xs; return; } if c == 2 { let [_, [.., b]] = xs; print!("b "); return; } if c == 3 { let [q, _] = xs; return; } xs[1] = mk(); print!("end "); }
fn d(c: i32) { let x = mk(); let f = move || { if c == 1 { let [_, a, ..] = x; return 1; } if c == 2 { let [.., b] = x; return 2; } print!("clos "); 3 }; let n = f(); print!("end{n} "); }
fn e(c: i32) -> Result<u32, String> { let x = mk(); let y = mk(); if c == 1 { let [_, a, ..] = x; Err("e")?; } if c == 2 { let [.., a] = y; return Ok(a.0); } let z: u32 = if c == 3 { "q".parse::<u32>().map_err(|e| e.to_string())? } else { 1 }; print!("end "); Ok(z) }
fn f(c: i32) { 'o: for i in 0..3 { let x = mk(); for j in 0..2 { if c == i * 2 + j { let [_, a, ..] = x; print!("c "); continue 'o; } if c == 6 + i * 2 + j { let [b, ..] = x; break 'o; } } print!("i{i} "); } print!("end "); }
fn g(c: i32) { let x = mk(); let r = 'b: { if c == 1 { let [_, a, ..] = x; break 'b 1; } if c == 2 { let [.., q] = x; return; } if c == 3 { break 'b 3; } 4 }; print!("r{r} "); }
fn h(c: i32) { let x; if c < 5 { x = mk(); if c == 1 { let [_, a, ..] = x; return; } if c == 2 { return } } print!("end "); }
fn i(c: i32) { let mut x = mk(); while c != 5 { if c == 1 { let [_, a, ..] = x; break; } if c == 2 { let [a, .., b] = x; x = mk(); print!("new "); return; } if c == 3 { x = [D(4), D(5), D(6), D(7)]; print!("n2 "); } if c == 4 { break } return } print!("end "); }
fn j(x: [D; 4], c: i32) -> D { match c { 1 => { let [a, ..] = x; a } 2 => { let [.., a] = x; return a; } 3 => { let [_, a @ .., _] = x; let [p, q] = a; q } _ => D(7) } }
fn k(c: i32) { let x = Box::new(mk()); if c == 1 { let [_, a, ..] = *x; return; } if c == 2 { let [.., b] = *x; print!("b "); } print!("end "); }
fn l(c: i32) { let x = mk(); std::thread::scope(|s| { if c == 1 { let [a, ..] = x; return; } print!("in "); }); print!("end "); }
fn m(c: i32) { let x = [mk(), mk()]; for [a, b, ..] in x { if c == 1 { drop(b); break; } if c == 2 { return; } } print!("end "); }
fn n(c: i32) { let x = mk(); if c == 1 { let [ref a, ..] = x; print!("r{} ", a.0); return; } if c == 2 { let [_, b, _, d] = x; drop(d); if b.0 == 1 { return; } } if c > 3 && { let [a, ..] = x; a.0 == 0 } { print!("y "); return; } print!("end "); }
fn run(name: &str, f: fn(i32)) { for c in 0..12 { print!("{name}{c}: "); if catch_unwind(AssertUnwindSafe(|| f(c))).is_err() { print!("caught"); } println!(); } }
fn main() { std::panic::set_hook(Box::new(|_| {})); run("a", a); run("b", b); run("c", c_); run("d", d); run("e", |c| { e(c); }); run("f", f); run("g", g); run("h", h); run("i", i); run("j", |c| { j(mk(), c); }); run("k", k); run("l", l); run("m", m); run("n", n); }
