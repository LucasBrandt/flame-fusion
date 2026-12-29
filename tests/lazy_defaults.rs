// Default for LazyCell, and extend for the unit.
use std::cell::*; use std::sync::*;
#[derive(Debug)] struct F(u8); impl Default for F { fn default() -> F { println!("made"); F(42) } }
#[derive(Default, Debug)] struct H { p: LazyCell<F>, n: u8 }
fn main() { let l: LazyCell<Mutex<F>> = Default::default(); println!("before"); l.lock().unwrap().0 += 1; println!("{:?}", l.lock().unwrap().0); let h = H::default(); println!("{:?} {}", h.n, h.p.0);
 let mut x = 0; let mut u = (); u.extend((0..5).map(|_| { x += 1; })); ().extend([(), ()]); println!("{}", x); }
