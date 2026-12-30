// Operands that wait, and what they have borrowed, in all places where temporaries end: with a panic at each step.
#![allow(warnings)]
thread_local!(static N: std::cell::Cell<i32> = std::cell::Cell::new(0));
fn tick() { N.with(|n| { n.set(n.get() - 1); if n.get() == 0 { print!("!! "); panic!("tick") } }) }
#[derive(Debug, PartialEq)] struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); if !std::thread::panicking() { tick() } } } fn d(n: i32) -> D { tick(); print!("+{n} "); D(n) }
struct P { a: D, b: D } struct T(D, D, D);
fn one(d: &D) -> D { D(d.0 + 100) } fn three(a: D, b: D, c: D) -> D { tick(); a } fn yes(a: D, b: D, c: D) -> bool { tick(); true } impl D { fn m(self, o: D, p: D) -> bool { tick(); true } }
fn tail() -> T { T(one(&d(1)), one(&d(2)), one(&d(3))) }
fn call() -> D { three(one(&d(1)), one(&d(2)), one(&d(3))) }
fn tup() -> (D, D, D) { (one(&d(1)), one(&d(2)), one(&d(3))) }
fn arr() -> [D; 3] { [one(&d(1)), one(&d(2)), one(&d(3))] }
fn meth() -> bool { one(&d(1)).m(one(&d(2)), one(&d(3))) }
fn strukt() -> P { P { b: one(&d(1)), a: one(&d(2)) } }
fn base() -> P { P { a: one(&d(1)), ..P { b: one(&d(2)), a: one(&d(3)) } } }
fn cmp() -> bool { (one(&d(1)), one(&d(2))) == (one(&d(3)), one(&d(4))) }
fn arm(n: i32) { let x = match n { 1 => (one(&d(1)), one(&d(2)), one(&d(3))), _ => (d(4), d(5), d(6)) }; }
fn stmt() { three(one(&d(1)), one(&d(2)), one(&d(3))); let x = three(one(&d(4)), one(&d(5)), one(&d(6))); }
fn cond() { if yes(one(&d(1)), one(&d(2)), one(&d(3))) { print!("yes "); } }
fn wh() { while yes(one(&d(1)), one(&d(2)), one(&d(3))) { break; } }
fn lazy(b: bool) -> bool { let r = b && yes(one(&d(1)), one(&d(2)), one(&d(3))); r || yes(one(&d(4)), one(&d(5)), d(6)) }
fn lazy1() -> bool { let r = yes(one(&d(1)), one(&d(2)), one(&d(3))) && yes(one(&d(4)), one(&d(5)), one(&d(6))); r }
fn clo() { let f = || (one(&d(1)), one(&d(2)), one(&d(3))); f(); let g = |x: &D| three(one(x), one(&d(2)), one(&d(3))); g(&d(7)); }
fn guard(n: i32) { match n { _ if yes(one(&d(1)), one(&d(2)), one(&d(3))) => {} _ => {} } }
fn block() { let x = { (one(&d(1)), one(&d(2)), one(&d(3))) }; let y = if true { three(one(&d(1)), one(&d(2)), one(&d(3))) } else { d(9) }; }
fn ret() -> T { return T(one(&d(1)), one(&d(2)), one(&d(3))); }
fn vecm() -> Vec<D> { vec![one(&d(1)), one(&d(2)), one(&d(3))] }
fn scrut() { match (one(&d(1)), one(&d(2)), one(&d(3))) { (a, _, _) => tick() } for x in [one(&d(1)), one(&d(2)), one(&d(3))] { break; } }
fn iflet() { if let (a, D(_), _) = (one(&d(1)), one(&d(2)), one(&d(3))) { tick() } }
fn nest() -> T { T(one(&d(1)), three(one(&d(2)), one(&d(3)), one(&d(4))), one(&d(5))) }
fn paren() -> T { (T(one(&d(1)), one(&d(2)), one(&d(3)))) }
fn some() -> Option<T> { Some(T(one(&d(1)), one(&d(2)), one(&d(3)))) }
fn all(name: &str, f: impl Fn()) { for n in 1..60 { print!("{name} {n}: "); N.with(|x| x.set(n)); print!("{}", if std::panic::catch_unwind(std::panic::AssertUnwindSafe(&f)).is_ok() { "ok" } else { "caught" }); let done = N.with(|x| x.replace(0)) > 0; println!(); if done { break; } } }
macro_rules! go { ($($f:ident($($a:expr),*)),*) => { $( all(stringify!($f), || { $f($($a),*); }); )* } }
fn main() { std::panic::set_hook(Box::new(|_| {}));
  go!(tail(), call(), tup(), arr(), meth(), strukt(), base(), cmp(), arm(1), stmt(), cond(), wh(), lazy(true), lazy(false), lazy1(), clo(), guard(1), block(), ret(), vecm(), scrut(), iflet(), nest(), paren(), some()); }
