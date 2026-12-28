struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
struct S { a: D, b: D, c: i32 }
enum E { X(D, D), Y { p: D, q: D }, Z }
fn mk() -> S { S { a: D(1), b: D(2), c: 3 } }
fn pair() -> (D, D, D) { (D(1), D(2), D(3)) }
fn e(n: i32) -> E { match n { 0 => E::X(D(1), D(2)), 1 => E::Y { p: D(3), q: D(4) }, _ => E::Z } }
fn main() {
    more(); println!();
    { let (_, b, _) = pair(); print!("b{} ", b.0); } println!();
    { let S { a, .. } = mk(); print!("a{} ", a.0); } println!();
    { let S { b, c, a: _ } = mk(); print!("b{}{} ", b.0, c); } println!();
    { let [_, x, ..] = [D(1), D(2), D(3)]; print!("x{} ", x.0); } println!();
    { let (_, (x, _)) = (D(1), (D(2), D(3))); print!("x{} ", x.0); } println!();
    for i in 0..3 { match e(i) { E::X(a, _) => print!("a{} ", a.0), E::Y { q, .. } => print!("q{} ", q.0), E::Z => print!("z ") } println!(); }
    for i in 0..3 { if let E::Y { p, .. } = e(i) { print!("p{} ", p.0) } println!(); }
    { let Some((x, _)) = Some((D(1), D(2))) else { return }; print!("x{} ", x.0); } println!();
    { let t = pair(); let (_, b, _) = t; print!("b{} ", b.0); drop(t.0); print!("| "); } println!();
    { let s = mk(); let S { a, .. } = s; print!("a{} ", a.0); drop(s.b); } println!();
    { let _ = pair(); print!("next "); let _x = D(9); let _ = D(8); } println!();
    { let v = vec![(D(1), D(2)), (D(3), D(4))]; for (a, _) in v { print!("a{} ", a.0) } } println!();
    { let f = |(a, _): (D, D)| print!("f{} ", a.0); f((D(1), D(2))); print!("after "); } println!();
    { let f = |_: D, b: D| print!("g{} ", b.0); f(D(1), D(2)); print!("after "); } println!();
    { fn h((a, _): (D, D), _: D) { print!("h{} ", a.0) } h((D(1), D(2)), D(3)); print!("after "); } println!();
    { let x; (x, _) = (D(1), D(2)); print!("x{} ", x.0); } println!();
}
#[allow(dead_code)]
fn more() {
    let x = D(1); _ = x; print!("kept "); _ = D(2); print!("gone "); let y; (_, y) = (D(3), D(4)); print!("y{} ", y.0);
}
