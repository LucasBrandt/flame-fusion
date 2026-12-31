#![allow(warnings)]
// Whatever is dropped may panic, wherever that is: what else is there is dropped all the same, although a pointer might have changed it.
use std::cell::Cell;
thread_local!(static BAD: Cell<i32> = Cell::new(0));
struct D(i32);
impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); if BAD.with(|b| b.get()) == self.0 { BAD.with(|b| b.set(0)); print!("! "); panic!() } } }
struct P { a: D, b: D }
enum E { Two(D, D), One(D), No }
fn p(a: i32, b: i32) -> P { P { a: D(a), b: D(b) } }
fn see(d: &D) -> i32 { d.0 }
fn raw<T>(x: &mut T) -> *mut T { x }
fn some(a: i32) -> Option<D> { Some(D(a)) }
fn base() { let mut v = P { a: D(1), ..P { a: D(2), b: D(3) } }; let _q = &raw mut v; let P { a, .. } = v; print!("end "); }
fn arg() { let mut v = P { a: D(1), b: D(see(&D(2)) + 1) }; let _q = &raw mut v; let _a = v.a; }
fn after_let() { let v = { let mut x = (D(1), see(&D(2))); let _q = &raw mut x; x }; let _a = v.0; let mut w = (p(3, 4), see(&D(5))); let _q = &raw mut w; let _b = w.0.a; }
fn assigned() { let mut v = None; let _q = &raw mut v; if let Some(_) = v { return } v = Some((D(1), D(see(&D(2)) + 1))); if let Some((_a, _)) = v { print!("in "); } }
fn returned(t: bool) { let mut v = p(1, 2); let _q = &raw mut v; let w = D(3); if t { return } let _a = v.a; }
fn late(t: bool) { let mut v; let w = D(3); v = p(1, 2); let _q = &raw mut v; if t { return } let _a = v.a; }
fn broken() { let mut v; loop { let w = D(3); v = p(1, 2); let _q = &raw mut v; break } let _a = v.a; }
fn asked(t: bool) -> Option<i32> { let mut v = p(1, 2); let _q = &raw mut v; let x = (D(3), if t { None } else { Some(1) }?); let _a = v.a; Some(1) }
fn waiting(t: bool) -> i32 { let mut v = p(1, 2); let _q = &raw mut v; let x = (D(3), if t { return 1 } else { 5 }); let _a = v.a; 2 }
fn matched() { let mut v; match some(3) { Some(ref d) => { v = p(1, 2); let _q = &raw mut v; } None => return }; let _a = v.a; }
fn matched_out(t: bool) { let mut v; match some(3) { Some(ref d) => { v = p(1, 2); let _q = &raw mut v; if t { return } } None => return }; let _a = v.a; }
fn iffed() { let mut v; if let Some(ref d) = some(3) { v = p(1, 2); let _q = &raw mut v; } else { return } let _a = v.a; }
fn iffed_else() { let mut v; if let None = some(3) { return } else { v = p(1, 2); let _q = &raw mut v; } let _a = v.a; }
fn looped() { let mut v; let mut i = 0; loop { for d in vec![D(3), D(4), D(5)] { v = p(1, 2); let _q = &raw mut v; if i == 0 { i = 1; } let E::No = E::No else { return }; let _a = v.a; break } break } }
fn iter_out() { let mut v; for d in vec![D(3), D(4), D(5)] { v = p(1, 2); let _q = &raw mut v; if d.0 == 3 { return } let _a = v.a; } }
fn whiled() { let mut n = 0; let mut v; while let Some(ref d) = some(3) { v = p(1, 2); let _q = &raw mut v; n += 1; if n == 2 { let _a = v.a; break } } }
fn while_out() { let mut v; while let Some(ref d) = some(3) { v = p(1, 2); let _q = &raw mut v; if d.0 == 3 { return } let _a = v.a; } }
fn tail() -> i32 { let mut v = p(1, 2); let _q = &raw mut v; if see(&D(3)) == 3 { print!("t "); } { v.b = D(4); see(&D(5)) }; let _a = v.a; see(&D(6)) }
fn guard() { let mut v = E::Two(D(1), D(2)); let _q = &raw mut v; match v { E::Two(_, _) if see(&D(3)) == 4 => {} E::Two(_a, _) => {} _ => {} } }
fn block_tail() { let mut v; let x = { v = p(1, 2); let _q = &raw mut v; see(&D(3)) }; let _a = v.a; }
fn unnamed() { let mut v = p(1, 2); let _q = &raw mut v; let _ = p(3, 4).a; let _ = D(5); D(6); let _a = v.a; }
fn half() { let mut v = p(1, 2); let _q = &raw mut v; let P { a: _x, .. } = p(3, 4); let _a = v.a; }
fn shadow() { let mut v = Some(p(1, 2)); let _q = &raw mut v; let Some(P { a, .. }) = v else { return }; let v = a; D(3); }
fn plus() { let mut v = p(1, 2); let _q = &raw mut v; v.b = D(3); let t = v.a; v.a = D(4); D(5); let _a = v.b; }
fn arm() { let mut v; match 1 { 1 => { v = p(1, 2); let _q = &raw mut v; see(&D(3)) } _ => return }; let _a = v.a; }
fn letelse() { let mut v = p(1, 2); let _q = &raw mut v; let (Some(ref _q), 1) = (some(3), 2) else { print!("e "); return }; let _a = v.a; }
fn first() { let mut v; let _w = D(3); let _q = { v = p(1, 2); &raw mut v }; { return; } let _a = v.a; }
fn based() { let mut v = P { a: D(1), ..P { a: D(3), b: D(2) } }; let _q = &raw mut v; v = P { b: D(4), ..P { a: D(5), b: D(6) } }; let P { a, b: _ } = v; print!("end "); }
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    if false { unsafe { *raw(&mut 1) = 2; } }
    let list: Vec<(&str, Box<dyn Fn() + std::panic::RefUnwindSafe>)> = vec![("base", Box::new(base)), ("arg", Box::new(arg)), ("after_let", Box::new(after_let)), ("assigned", Box::new(assigned)), ("returned", Box::new(|| returned(true))), ("returned f", Box::new(|| returned(false))),
        ("late", Box::new(|| late(true))), ("late f", Box::new(|| late(false))), ("broken", Box::new(broken)), ("asked", Box::new(|| { asked(true); })), ("asked f", Box::new(|| { asked(false); })), ("waiting", Box::new(|| { waiting(true); })), ("waiting f", Box::new(|| { waiting(false); })),
        ("matched", Box::new(matched)), ("matched_out", Box::new(|| matched_out(true))), ("matched_out f", Box::new(|| matched_out(false))), ("iffed", Box::new(iffed)), ("iffed_else", Box::new(iffed_else)), ("looped", Box::new(looped)), ("iter_out", Box::new(iter_out)), ("whiled", Box::new(whiled)), ("while_out", Box::new(while_out)),
        ("tail", Box::new(|| { tail(); })), ("guard", Box::new(guard)), ("block_tail", Box::new(block_tail)), ("unnamed", Box::new(unnamed)), ("half", Box::new(half)), ("shadow", Box::new(shadow)), ("plus", Box::new(plus)), ("first", Box::new(first)), ("based", Box::new(based)), ("arm", Box::new(arm)), ("letelse", Box::new(letelse))];
    for (n, f) in &list { for bad in 0..7 { print!("{n} {bad}: "); BAD.with(|b| b.set(bad)); let r = std::panic::catch_unwind(|| f()); println!("{}", r.is_err()); } }
}
