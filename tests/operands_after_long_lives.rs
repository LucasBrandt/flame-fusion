// In which order arguments that wait are dropped, in a function after one whose temporaries live longer.
use std::panic;
struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
struct R<'a>(&'a D);
fn d(n: i32) -> D { D(n) } fn boom(d: D) -> D { panic!() } fn two(a: D, b: D) -> D { a }
fn a1() { let r = R(&d(1)); let q = R(&d(4)); a2(); print!("{} ", r.0.0 + q.0.0); }
fn a2() { let _r = panic::catch_unwind(a3); print!("- "); let r = R(&d(1)); let q = R(&d(4)); print!("{} ", r.0.0 + q.0.0); }
fn a3() { let v = [d(1), two(d(2), boom(d(3))), d(4)]; }
fn main() { panic::set_hook(Box::new(|_| {})); a1(); println!(); let _r = panic::catch_unwind(a3); println!(); let w = R(&d(7)); let _r = panic::catch_unwind(|| { let v = [d(1), two(d(2), boom(d(3))), d(4)]; }); println!("{}", w.0.0); }
