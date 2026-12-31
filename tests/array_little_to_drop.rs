#![allow(warnings)]
struct D(i32);
impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
struct M(i32);
fn a(v: [(M, D); 2]) { let [(_m, _), _] = v; }
fn b(v: [(M, D); 2], t: bool) { if t { let [_, (_m, _)] = v; } }
fn c(v: [Option<(M, D)>; 3]) { if let [_, Some((_m, _)), _] = v { print!("in "); } }
fn d(v: [(M, D); 2]) { let [(_m, _d), _] = v; }
fn e(v: [(String, D); 2]) { let [(_m, _), _] = v; }
fn f<T, U>(v: [(T, U); 2]) { let [(_m, _), _] = v; }
fn g<T: Copy, U>(v: [(T, U); 2]) { let [(_m, _), _] = v; }
fn h<T, U>(v: [(T, U); 2]) { let [_, (_, _m)] = v; }
fn two() -> [(M, D); 2] { [(M(0), D(1)), (M(0), D(2))] }
fn main() {
    a(two()); println!(); b(two(), true); println!(); b(two(), false); println!(); c([Some((M(1), D(1))), Some((M(1), D(2))), Some((M(1), D(3)))]); println!(); d(two()); println!();
    e([(String::new(), D(1)), (String::new(), D(2))]); println!(); f([(1, D(1)), (2, D(2))]); println!(); f([(D(1), 1), (D(2), 2)]); println!(); f([(D(1), D(2)), (D(3), D(4))]); println!(); g([(1, D(1)), (2, D(2))]); println!(); h([(D(1), 5), (D(2), 6)]); println!();
}
