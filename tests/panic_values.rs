// #[track_caller] functions as values, and destructors that panic: what is left is dropped all the same.
use std::panic::{catch_unwind, Location};
#[track_caller] fn loc() -> u32 { Location::caller().column() }
#[track_caller] fn boom(x: i32) -> i32 { if x > 1 { panic!("boom {x}") } x }
fn twice(f: impl Fn(i32) -> i32) -> i32 { f(1) + f(2) }
fn ptr(f: fn(i32) -> i32) -> i32 { f(1) + f(2) }
struct S { f: fn(i32) -> i32 }
struct D(&'static str); impl Drop for D { fn drop(&mut self) { eprintln!("drop {}", self.0); if self.0 == "bad" { panic!("in drop"); } } }
fn main() {
    let _ = catch_unwind(|| twice(boom));
    let _ = catch_unwind(|| ptr(boom));
    let _ = catch_unwind(|| (S { f: boom }.f)(3));
    let _ = catch_unwind(|| Some(2).map(boom));
    let _ = catch_unwind(|| { let _a = D("a"); let _b = D("bad"); let _c = D("c"); });
    let _ = catch_unwind(|| { let v = vec![D("x"), D("bad"), D("y")]; drop(v); });
    let _ = catch_unwind(|| { let _t = (D("1"), D("bad"), D("3")); });
}
