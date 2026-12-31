// Temporaries, matches, tails, moves out of parts, arguments and early returns: when each value is dropped.
use std::cell::*; use std::rc::Rc;
struct D(&'static str); impl Drop for D { fn drop(&mut self) { print!("-{} ", self.0) } }
impl D { fn get(&self) -> i32 { print!("get{} ", self.0); 1 } fn opt(&self) -> Option<i32> { Some(2) } fn none(&self) -> Option<i32> { None } fn me(&self) -> &D { self } }
struct P { a: D, b: D, c: (D, D) }
fn mk(s: &'static str) -> D { print!("+{s} "); D(s) }
fn tail() -> i32 { let _x = mk("x"); mk("t").get() }
fn tail_ref(c: &RefCell<i32>) -> i32 { let _g = mk("g"); *c.borrow() + mk("u").get() }
fn iflet() { if let Some(_) = mk("c").none() { print!("yes ") } else { print!("else ") } println!("after"); if let Some(n) = mk("d").opt() { print!("yes{n} ") } println!("after"); }
fn mat() { match mk("m").opt() { Some(_) => print!("arm "), None => {} } println!("|"); match mk("n").get() { 1 if mk("guard").get() == 1 => print!("arm "), _ => {} } println!("|"); }
fn whiles() { let v = RefCell::new(vec![1, 2]); while let Some(x) = { let r = v.borrow_mut().pop(); r } { let _d = mk("w"); print!("{x} "); } println!("|"); }
fn partial() { let p = P { a: mk("a"), b: mk("b"), c: (mk("c0"), mk("c1")) }; let P { b, c: (_, y), .. } = p; print!("moved "); drop(y); print!("mid "); let _k = b; println!("end"); }
fn shadow() { let x = mk("1"); let x = (x, mk("2")); let _ = mk("3"); let _y = &mk("4"); let (ref _z, _) = (mk("5"), mk("6")); println!("{}", x.0.0); }
fn args(_: D, _a: D, (_b, _): (D, D)) { println!("body"); }
fn early(n: i32) -> Option<D> { let a = mk("ea"); let _b = mk("eb"); if n == 0 { return None } let c = if n == 1 { a } else { mk("ec") }; mk("ed").none()?; Some(c) }
fn assign() { let mut x = mk("old"); x = mk("new"); print!("set "); let y; y = mk("late"); let mut o = Some(mk("o")); o = None; let v = vec![mk("v0"), mk("v1")]; for d in v { if d.0 == "v0" { continue } print!("in "); } println!("end {} {}", x.0, y.0); let _ = o; }
fn cond() { let c = mk("i").get() == 1 && mk("j").get() == 2 || mk("k").get() == 1; println!("{c}"); let z = mk("l").me().0; print!("{z} "); println!(); let _s = [mk("s0"), mk("s1")]; let b: Box<dyn Fn() -> i32> = { let q = mk("q"); Box::new(move || q.get()) }; println!("{}", b()); }
fn blocks() { let n = { let _a = mk("ba"); &mk("bt").get() }; println!("{n}"); let r = Rc::new(mk("rc")); let w = Rc::downgrade(&r); { let _r2 = r; print!("in "); } println!("{}", w.upgrade().is_none()); let s = loop { let _l = mk("lp"); break mk("br") }; println!("{}", s.0); }
fn main() { println!("{}", tail()); println!("{}", tail_ref(&RefCell::new(1))); iflet(); mat(); whiles(); partial(); println!(); shadow(); println!(); args(mk("p"), mk("q"), (mk("r"), mk("s"))); println!(); for n in 0..3 { let e = early(n); println!("{}", e.is_some()); } println!(); assign(); println!(); cond(); println!(); blocks(); println!(); let c = { let d = mk("cl"); move |x: i32| { let _ = &d; x } }; println!("{}", c(1)); let p = std::panic::catch_unwind(|| { let _a = mk("pa"); let _b = [mk("pb"), panic!("x")]; }); println!("{}", p.is_err()); }
