// `let m = { let m = make(); .. };`, where dropping the inner one panics.
#![allow(warnings)]
struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); if !std::thread::panicking() { tick() } } } fn d(n: i32) -> D { tick(); print!("+{n} "); D(n) }
struct P { a: D, b: D } enum E { One(D), Two(D, D), No } struct L { v: Vec<D>, o: Option<D>, b: Box<D>, p: P }
fn pass(x: D) -> D { tick(); print!("p{} ", x.0); x } fn eat(x: D, y: D) { tick(); print!("eat{},{} ", x.0, y.0); } fn eat1(_: D, z: D) { tick(); print!("eatw{} ", z.0); } fn peek(x: &D) -> i32 { x.0 } fn mk(o: bool, n: i32) -> Option<D> { tick(); if o { Some(d(n)) } else { None } } fn res(o: bool, n: i32) -> Result<D, D> { if o { Ok(d(n)) } else { Err(d(-n)) } } fn sel(p: P, c: bool) -> D { tick(); if c { p.a } else { p.b } }
fn boom(c: bool) { tick(); if c { panic!("boom") } } struct It(i32); impl Iterator for It { type Item = D; fn next(&mut self) -> Option<D> { tick(); self.0 -= 1; if self.0 > 0 { Some(d(self.0 + 100)) } else { None } } }
thread_local!(static N: std::cell::Cell<i32> = std::cell::Cell::new(0));
fn tick() { N.with(|n| { n.set(n.get() - 1); if n.get() == 0 { print!("!! "); panic!("tick") } }) }
fn g0(t: i32) -> Option<D> {
    let mut v1 = { let mut m = vec![{ let mut m = vec![d(1), d(2), d(3)]; m.pop().unwrap_or(d(4)) }, sel(P { b: d(5), a: d(6) }, t==1)]; m.pop().unwrap_or(d(7)) };
    eat(v1, pass((if t>2 { d(8) } else { d(9) })));
    print!("tail "); mk(false, 10)
}
fn all(name: &str, f: fn(i32) -> Option<D>) { for t in 0..4 { for n in 1..90 { print!("{name} {t} {n}: "); N.with(|x| x.set(n)); match std::panic::catch_unwind(|| f(t)) { Ok(o) => print!("=> {} ", o.is_some()), Err(_) => print!("caught ") } let done = N.with(|x| x.replace(0)) > 0; println!(); if done { break; } } } }
fn main() { std::panic::set_hook(Box::new(|_| {})); all("g0", g0);  }
