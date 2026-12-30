// The second arm asks for no more than the first did, so it takes nothing out of the array. The third does.
struct D(u32);
impl Drop for D { fn drop(&mut self) { print!("d{} ", self.0); } }
const LOW: u32 = 0;
fn mk(n: u32) -> [D; 4] { [D(n), D(1), D(2), D(3)] }
fn a(n: u32) { match mk(n) { [D(LOW..=5), .., x] => print!("{} ", x.0), [D(LOW..=5), x @ .., y] if n < 9 => { let _x = x; print!("{} ", y.0); } _ => print!("other ") } }
fn b(n: u32) { match mk(n) { [D(LOW..=5), .., x] => print!("{} ", x.0), [D(LOW..=6), x @ .., y] if n < 9 => { let _x = x; print!("{} ", y.0); } _ => print!("other ") } }
fn c(n: u32) { match mk(n) { [D(3), ref x @ .., _] => print!("{} ", x.len()), [D(3), _, x, _] => print!("{} ", x.0), [.., D(4)] => {} _ => print!("other ") } }
fn d(n: u32) { match mk(n) { [D(3), _, D(2), _] => print!("in "), [D(3), x, ..] => print!("{} ", x.0), [x, ..] if x.0 == 6 => print!("six "), _ => print!("other ") } }
fn main() { for f in [a, b, c, d] { for n in 0..8 { print!("{n}: "); f(n); println!(); } } }
