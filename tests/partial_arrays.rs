struct L(u32);
impl Drop for L { fn drop(&mut self) { print!("{} ", self.0); } }
struct S { a: L, b: L, c: L }
fn main() {
    { let [_, _b, _, _] = [L(1), L(2), L(3), L(4)]; print!("| "); } println!();
    { let (_, _b, _, _) = (L(1), L(2), L(3), L(4)); print!("| "); } println!();
    { let S { b: _b, .. } = S { a: L(1), b: L(2), c: L(3) }; print!("| "); } println!();
    { let x = [L(1), L(2), L(3), L(4)]; let [_, _b, _, _] = x; print!("| "); } println!();
    { let x = (L(1), L(2), L(3), L(4)); let (_, _b, _, _) = x; print!("| "); } println!();
    { let x = [L(1), L(2), L(3), L(4)]; let [_, _b @ .., _] = x; print!("| "); } println!();
    { match [L(1), L(2), L(3), L(4)] { [_, _b, ..] => print!("| ") } } println!();
    { let x = [(L(1), L(5)), (L(2), L(6)), (L(3), L(7))]; let [_, (_b, _), _] = x; print!("| "); } println!();
}
