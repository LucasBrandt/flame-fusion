// The same in parameters, fields, tuples, closures and loops.
#![allow(warnings)]
struct D(i32); impl Drop for D { fn drop(&mut self) { print!("{} ", self.0); } }
fn mk() -> [D; 5] { [D(0), D(1), D(2), D(3), D(4)] }
fn f1([_, a, ..]: [D; 5]) { print!("| "); } fn f2([_, a, _, b @ .., _]: [D; 5], x: D) { print!("| "); } fn f3((x, [_, _, a, ..]): (D, [D; 5])) { print!("| "); } fn f4(_: D, [.., a, _]: [D; 5], [b, ..]: [D; 5]) { print!("| "); }
struct S { l: [D; 5] } impl S { fn go(self, c: bool) { if c { let [_, _, a, ..] = self.l; print!("- "); } print!("| "); } }
fn m(c: i32) { let x = mk(); match x { [_, _, a, ..] if c == 0 => print!("a "), [b, .., e] if c == 1 => print!("b "), [_, y @ .., _] if c == 2 => print!("c "), _ => print!("d ") } print!("| "); }
fn w(c: bool) { let x = mk(); let y = mk(); if c { let ([_, a, ..], [.., b, _]) = (x, y); print!("- "); } print!("| "); }
fn main() { f1(mk()); println!(); f2(mk(), D(9)); println!(); f3((D(9), mk())); println!(); f4(D(8), mk(), mk()); println!(); S { l: mk() }.go(true); println!(); S { l: mk() }.go(false); println!(); for i in 0..4 { m(i); println!(); } w(true); println!(); w(false); println!();
  let f = |[_, a, _, b, _]: [D; 5], x: D| print!("| "); f(mk(), D(7)); println!(); for [_, a, ..] in [mk(), mk()] { print!("| "); } println!(); let v: Vec<D> = vec![mk()].into_iter().map(|[_, a, ..]| a).collect(); println!(); }
