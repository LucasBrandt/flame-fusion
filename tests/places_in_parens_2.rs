#![allow(unused)]
use std::panic::catch_unwind as c;
#[track_caller] fn t(x: u32) -> u32 { panic!("{x}") }
struct S; impl S { #[track_caller] fn m(&self) -> u32 { panic!() } #[track_caller] fn new() -> S { panic!() } }
impl std::ops::Neg for S { type Output = u32; #[track_caller] fn neg(self) -> u32 { panic!("neg") } }
impl std::ops::Add for S { type Output = u32; #[track_caller] fn add(self, _: S) -> u32 { panic!("add") } }
fn main() {
    let z = std::hint::black_box(0usize); let v: Vec<u32> = vec![]; let a = [1u8]; let i = i32::MIN + z as i32; let s = "é";
    let _ = c(|| { let x = (t(1)); });
    let _ = c(|| { let x = ((S::new())); });
    let _ = c(|| { let x = (S.m()); });
    let _ = c(|| { let x = (a[z + 1]); });
    let _ = c(|| { let x = (v[z + 1]); });
    let _ = c(|| { let x = (&v[z + 1..]); });
    let _ = c(|| { let x = (&s[z + 1..]); });
    let _ = c(|| { let x = (-i); });
    let _ = c(|| { let x = (-S); });
    let _ = c(|| { let x = (S + S); });
    let _ = c(|| { let x = (1usize / z) as u8; });
    let _ = c(|| { let x = ((|| -> u32 { panic!("in") })()); });
    let _ = c(|| { let mut k = z as u8; (k -= 1); });
}
