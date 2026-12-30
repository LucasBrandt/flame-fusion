// The same if the variable gets another array afterwards, with a panic before and after, and where the branch returns.
#![allow(warnings)]
struct D(i32); impl Drop for D { fn drop(&mut self) { print!("{} ", self.0); } }
fn mk(n: i32) -> [D; 5] { [D(n), D(n + 1), D(n + 2), D(n + 3), D(n + 4)] }
fn f(c: i32, p: bool) { let mut x = mk(0); if c == 1 { let [_, a, ..] = x; } x = mk(10); print!("| "); if p { panic!() } }
fn g(c: i32, p: bool) { let x = mk(0); if c == 1 { let [_, a, ..] = x; if p { panic!() } return; } print!("| "); if p { panic!() } }
fn h(c: i32, p: bool) { let mut x = mk(0); x = mk(5); let [_, a, ..] = x; x = mk(10); print!("| "); if p { panic!() } }
fn i(c: i32, p: bool) { let x = mk(0); if p { panic!() } let [_, a, ..] = x; print!("| "); }
fn j(c: i32, p: bool) { { let x = mk(0); if c == 1 { let [_, a, ..] = x; } print!("| "); if p { panic!() } return; }; }
fn main() { std::panic::set_hook(Box::new(|_| {})); for (n, f) in [f as fn(i32, bool), g, h, i, j].iter().enumerate() { for c in 0..3 { for p in [false, true] { print!("{n} {c} {p}: "); let r = std::panic::catch_unwind(|| f(c, p)); println!("{}", r.is_ok()); } } } }
