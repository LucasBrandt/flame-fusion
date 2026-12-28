// A destructor may catch its own panics, even while another one is under way.
use std::panic::catch_unwind;
struct D; impl Drop for D { fn drop(&mut self) { let r = catch_unwind(|| { let v: Vec<i32> = vec![]; v[0] }); eprintln!("{} {}", r.is_err(), std::thread::panicking()); } }
fn main() { let r = catch_unwind(|| { let _d = D; None::<i32>.unwrap() }); println!("{}", r.is_err()); let _d = D; let r = catch_unwind(|| { let _d = D; }); println!("{}", r.is_err()); }
