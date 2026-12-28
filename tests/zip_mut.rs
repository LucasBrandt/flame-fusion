fn a(o: &mut Vec<i32>) { for (x, y) in [1, 2].iter().zip(o) { *y = *x; } }
fn b(o: &mut [i32]) { for (x, y) in [3, 4].iter().zip(o) { *y = *x; } }
fn c(o: &mut [i32]) { for (x, y) in [5, 6].iter().zip(&mut *o) { *y = *x; } }
fn d(o: &mut [i32]) { for (x, y) in o.into_iter().zip([7, 8]) { *x = y; } }
fn e(o: &mut [i32]) { for (_, y) in [1].iter().chain(&[2]).zip(o.iter_mut().chain(&mut [1])) { *y += 1; } }
fn main() { let mut v = vec![0, 0]; a(&mut v); println!("{v:?}"); b(&mut v); println!("{v:?}"); c(&mut v); println!("{v:?}"); d(&mut v); println!("{v:?}"); e(&mut v); println!("{v:?}"); }
