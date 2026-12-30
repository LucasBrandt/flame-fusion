use std::collections::*; fn t(f: impl FnOnce() + std::panic::UnwindSafe) { println!("{}", std::panic::catch_unwind(f).is_err()); } fn set(x: &mut i32, v: i32) { *x = v; }
#[derive(Clone, Debug)] struct S { a: [i32; 2], v: Vec<Vec<i32>>, q: VecDeque<i32> }
fn main() { let n = std::hint::black_box(9usize); let s = S { a: [1, 2], v: vec![vec![1]], q: VecDeque::from([1]) };
 { let mut s = s.clone(); t(move || { set(&mut s.a[n], 5); println!("{s:?}"); }); } { let mut s = s.clone(); t(move || { set(&mut s.v[0][n], 5); println!("{s:?}"); }); } { let mut s = s.clone(); t(move || { set(&mut s.v[n][0], 5); println!("{s:?}"); }); } { let mut s = s.clone(); t(move || { set(&mut s.q[n], 5); println!("{s:?}"); }); }
 { let mut s = s.clone(); t(move || { let r = &mut s.v[0]; let p = &mut r[1..]; set(&mut p[0], 5); println!("{s:?}"); }); } { let mut s = s.clone(); t(move || { s.q[n] = 5; println!("{s:?}"); }); } { let mut s = s.clone(); t(move || { s.q[n] += 5; println!("{s:?}"); }); } { let mut s = s.clone(); t(move || { for i in 0..3 { let x = &mut s.a[i]; *x += 1; println!("{i}"); } }); }
}
