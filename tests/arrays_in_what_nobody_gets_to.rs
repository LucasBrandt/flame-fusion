// An array that is taken apart where control never gets to stays whole, and so is dropped from its first item on.
use std::panic;
struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
fn d(n: i32) -> D { D(n) } fn some(n: i32) -> Option<i32> { if n > 0 { Some(n) } else { None } }
fn a1(p: bool) -> i32 { let v = [d(1), d(2), d(3)]; let _ = &v else { let [x, _y @ ..] = v; return x.0; }; if p { panic!() } 1 }
fn a2(p: bool) -> i32 { let v = [d(1), d(2), d(3)]; let (Some(_) | _) = some(1) else { let [_x, y @ ..] = v; return y.len() as i32; }; if p { panic!() } 1 }
fn a3(p: bool) -> i32 { let v = [d(1), d(2), d(3)]; if let _n = some(1) { print!("in "); } else { let [x, ..] = v; return x.0; } if p { panic!() } 1 }
fn a4(p: bool) -> i32 { let v = [d(1), d(2), d(3)]; let Some(_n) = some(p as i32) else { let [x, ..] = v; return x.0; }; if p { panic!() } 1 }
fn a5(p: bool) -> i32 { let v = [d(1), d(2), d(3)]; let (_a, _b) = (1, p) else { let [x, ..] = v; return x.0; }; if p { panic!() } 1 }
fn a6(p: bool) -> i32 { let v = [d(1), d(2), d(3)]; while let _ = 1 { if p { panic!() } return 2; } let [x, ..] = v; x.0 }
fn main() { panic::set_hook(Box::new(|_| {})); let all: [fn(bool) -> i32; 6] = [a1, a2, a3, a4, a5, a6];
    for (i, f) in all.iter().enumerate() { for p in [false, true] { print!("{} ", i + 1); println!("{:?}", panic::catch_unwind(|| f(p)).ok()); } } }
