use std::fmt::Debug;
struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
fn safe<T, F: FnOnce() -> T>(f: F) -> T { f() }
trait Tst { fn res(&self) -> bool; } impl<T: Fails, A: Clone + Debug, B: Clone + Debug> Run<(A, B)> for fn(A, B) -> T { fn run(&self, a: Vec<(A, B)>) -> usize { fn go<T: Fails, A: Clone + Debug, B: Clone + Debug>(self_: fn(A, B) -> T, a: Vec<(A, B)>) -> usize { let mut n = 0; for t in a { let (x, y) = t.clone(); let r = safe(move || { self_(x, y) }); if r.fails() { n += 1; print!("{t:?} "); } } n } let self_ = *self; go(self_, a) } }
trait Run<X> { fn run(&self, a: Vec<X>) -> usize; } trait Fails { fn fails(&self) -> bool; } impl Fails for bool { fn fails(&self) -> bool { !self } } impl Fails for D { fn fails(&self) -> bool { self.0 == 0 } }
fn lt(a: i32, b: u8) -> bool { a < b as i32 } fn mk(a: i32, b: i32) -> D { D(a - b) }
fn main() { println!("{}", (lt as fn(i32, u8) -> bool).run(vec![(1, 2), (2, 1), (3, 3)])); println!("{}", (mk as fn(i32, i32) -> D).run(vec![(1, 2), (2, 2), (3, 3)])); let f: fn(i32, i32) -> D = |a, b| D(a * b); for i in 0..3 { let g = safe(move || f(i, 5)); println!("{}", g.0); } let o = Some(f); for i in 0..2 { if let Some(h) = o { safe(move || h(i, 1)); } let v = [f; 2]; let w = v; println!("{}", v[0](1, 1).0 + w[1](2, 2).0); } }
