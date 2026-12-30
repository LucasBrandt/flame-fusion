// The variables after a `..` in the pattern of an array come from the last one on, and go the other way round.
#![allow(warnings)]
#[derive(Debug)] struct D(i32); impl Drop for D { fn drop(&mut self) { print!("{} ", self.0); } }
fn mk() -> [D; 6] { [D(0), D(1), D(2), D(3), D(4), D(5)] }
fn par([a, .., b, c]: [D; 6]) { print!("| "); } fn par2([a, r @ .., b, (c)]: [D; 6], z: D) { print!("| "); }
fn main() {
  { let [a, .., b, c, d] = mk(); print!("| "); } println!(); { let [a, r @ .., b, c] = mk(); print!("| "); } println!(); { let [r @ .., b, c, d] = mk(); print!("| "); } println!();
  { let x = mk(); match x { [a, b, .., c, d] => print!("| ") } } println!(); { if let [a, .., D(1..), c, d] = mk() { print!("| "); } } println!(); { let ([a, .., b, c], e) = (mk(), D(9)); print!("| "); } println!();
  { let [.., [a, .., b, c], [d, e, f, .., g, h]] = [[D(1), D(2), D(3), D(4), D(5)], [D(6), D(7), D(8), D(9), D(10)]]; print!("| "); } println!(); { let [a, b, c, d, e, f] = mk(); print!("| "); } println!(); { let (a, .., b, c) = (D(1), D(2), D(3), D(4)); print!("| "); } println!();
  par(mk()); println!(); par2(mk(), D(7)); println!(); let f = |[a, .., b, c]: [D; 6]| print!("| "); f(mk()); println!(); for [a, .., b, c] in [mk()] { print!("| "); } println!(); { let [ref a, .., ref b, c] = mk(); print!("| "); } println!();
  { let v = mk(); let [a, .., b, c] = &v; println!("{a:?}{b:?}{c:?}"); } println!();
}
