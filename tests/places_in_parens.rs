#![allow(unused)]
use std::panic::catch_unwind as c;
macro_rules! my { ($x:expr) => { $x } }
fn t(x: u32) -> u32 { x }
fn main() {
    let z = std::hint::black_box(0u32); let v: Vec<u32> = vec![];
    let _ = c(|| { let x: u32 = (panic!("a")); });
    let _ = c(|| { while (panic!("b")) {} });
    let _ = c(|| { if (((panic!("c")))) {} });
    let _ = c(|| { t((unreachable!())) });
    let _ = c(|| { let x = (z - 1); });
    let _ = c(|| { let x = (my!(z - 1)); });
    let _ = c(|| { let x = (v[1]); });
    let _ = c(|| { let x = ((None::<u32>.unwrap())); });
    let _ = c(|| { let x = (1 / z) + 1; });
    let _ = c(|| { let x = (assert!(z == 1)); });
}
