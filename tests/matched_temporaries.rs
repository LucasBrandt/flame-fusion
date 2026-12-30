#[derive(Debug, Clone, Copy, PartialEq)] enum E { A(i32), B }
fn mk() -> E { E::A(3) }
fn main() {
  match 5 { ref mut z => { *z += 1; println!("{z}") } }
  match mk() { E::A(ref mut n) if *n > 9 => println!("{n}"), ref mut e => { println!("{e:?}"); *e = E::B; println!("{e:?}"); } }
  match (1, 'a') { (ref mut a, ref mut b) => { *a = 5; *b = 'z'; println!("{a}{b}") } }
  match Some(3) { Some(ref mut x) if *x > 9 => println!("big"), Some(ref mut x) => { *x *= 2; println!("{x}") } None => {} }
  match "x".to_string() { ref mut s => { s.push('y'); println!("{s}") } }
  if let ref mut q = 3 { *q += 1; println!("{q}"); } let ref mut w = 4; *w += 1; println!("{w}"); while let ref mut r = 1 { *r += 1; println!("{r}"); break; }
  match (1 + 1) { ref mut n @ 1..=5 => { *n = 9; println!("{n}") } _ => {} } match [1, 2, 3] { [ref mut a, .., ref mut c] => { std::mem::swap(a, c); println!("{a}{c}") } }
  let r = match 7 { ref mut z => { let y = &mut *z; *y += 1; *y } }; println!("{r}");
  let t = match &mut 5 { z => { *z += 1; *z } }; println!("{t}"); match &mut Some(1) { Some(x) => { *x += 1; println!("{x}") } None => {} }
}
