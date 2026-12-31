#![allow(warnings)]
struct D(i32);
impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
type A = [Option<D>; 2];
fn some() -> A { [Some(D(1)), Some(D(2))] }
fn one(v: A) { match v { [Some(_), None] => {} [Some(_), Some(_)] => { return; } _ => {} } if let [Some(_x), None] = v {} }
fn two(v: A) { match v { [Some(_), None] => {} [Some(_), Some(_)] => { return; } _ => {} } if let [Some(_x), _] = v {} }
fn three(v: A) { match v { [None, _] => { print!("n "); } [Some(_), Some(_)] => { return; } _ => {} } if let [Some(_x), None] = v {} }
fn four(v: A) { match v { [Some(_), None] => {} [None, Some(_)] => {} [Some(_), Some(_)] => return, _ => {} } if let [Some(_x), None] = v {} }
fn five(v: [Result<D, D>; 2]) { match v { [Ok(_), Err(_)] => {} [Ok(_), Ok(_)] => return, _ => {} } if let [Ok(_x), Err(_)] = v {} }
fn six(v: A) { match v { [Some(ref x), None] if x.0 == 1 => {} [Some(_), Some(ref y)] if y.0 == 3 => {} [Some(_), Some(_)] => return, _ => {} } if let [Some(_x), None] = v {} }
fn seven(v: A) { if let [Some(_), None] | [None, Some(_)] = v { return } match v { [Some(_), Some(_)] => return, _ => {} } if let [Some(_x), None] = v {} }
fn eight(v: [Option<D>; 3]) { match v { [Some(_), None, _] => {} [Some(_), _, None] => {} [Some(_), Some(_), Some(_)] => return, _ => {} } if let [Some(_x), None, _] = v {} }
fn nine(v: A) { match v { [Some(_), None] => {} [_, Some(_)] => return, _ => {} } if let [Some(_x), None] = v {} }
fn ten(v: A) { match v { [_, None] => {} [None, _] => {} [Some(_), Some(_)] => return, } if let [Some(_x), _] = v {} }
fn eleven(v: A, w: (Option<i32>, Option<i32>)) { match (&v, w) { ([Some(_), None], _) => {} (_, (Some(1), _)) => return, _ => {} } if let [Some(_x), None] = v {} }
fn main() {
    one(some()); println!(); two(some()); println!(); three(some()); println!(); four(some()); println!(); five([Ok(D(1)), Ok(D(2))]); println!(); six(some()); println!(); seven(some()); println!();
    eight([Some(D(1)), Some(D(2)), Some(D(3))]); println!(); nine(some()); println!(); ten(some()); println!(); eleven(some(), (Some(1), None)); println!();
}
