#![allow(warnings)]
// Arrays are dropped in pieces, the last one first, also where only a pattern that did not fit has ruled something out.
struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0) } }
fn d(n: i32) -> D { D(n) }
type A = [Option<D>; 2];
fn f19(t: i32) { let mut v: A = [Some(d(1017)), Some(d(1018))]; let ([None, None]) = v else { return  }; match v { [Some(_v331), None] if t < 4 => {  } [Some(_v333), None] => {  } _ => {  } } }
fn f15(t: i32) { let mut v: A = [None, Some(d(734))]; if t == 1 { return; } match v { [Some(_v283), None] if t & 2 == 0 => {  return; } [Some(_), Some(_v285)] if t & 2 == 0 => {  } [Some(_), Some(_v286)] => { print!("- "); } _ => {  } } v = [Some(d(738)), Some(d(739))]; }
fn f18(t: i32) { let mut v: A = [Some(d(1017)), Some(d(1018))]; let ([None, Some(_)]) = v else { return  }; match v { [Some(_v316), Some(_)] if t % 2 == 0 => {  } [Some(_), _v317] => {  } _ => {  } } }
fn main() { for t in 0..6 { print!("{t}: "); f19(t); print!("| "); f15(t); print!("| "); f18(t); print!("| "); m1(t); print!("| "); m2(t); print!("| "); m3(t); print!("| "); m4(t); println!(); } }
fn m1(t: i32) { let mut v: A = [Some(d(1)), Some(d(2))]; if matches!(v, [None, _]) { print!("x "); } match v { [Some(_a), None] => {} _ => {} } }
fn m2(t: i32) { let mut v: A = [Some(d(1)), Some(d(2))]; if matches!(v, [Some(_), _]) { return; } match v { [Some(_a), None] => {} _ => {} } }
fn m3(t: i32) { let mut v = (E::X(d(0)), [d(1), d(2)]); if t == 1 { if let (E::Y, [_a, _]) = v { return; } return; } if t == 2 { if let (E::Y, [_, _]) = v { return; } return; } }
enum E { X(D), Y }
fn m4(t: i32) { let mut v = [E::X(d(1)), E::X(d(2))]; match v { [E::X(ref a), E::Y] => {} [E::Y, _] => {} [E::X(_a), _] if t == 1 => {} [E::X(_), E::X(_)] if t == 2 => return,  _ => { print!("z "); return; } } }
