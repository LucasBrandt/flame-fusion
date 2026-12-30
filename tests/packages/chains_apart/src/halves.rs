// An array of which a condition has taken something before the rest of it did not hold.
struct D(u32);
impl Drop for D {
    fn drop(&mut self) {
        print!("d{} ", self.0);
    }
}
fn mk(n: u32) -> [D; 3] {
    [D(n), D(1), D(2)]
}
fn one(c: u32) {
    if let [D(0 | 2), x @ ..] = mk(c) && c > 0 {
        print!("in{} ", x.len());
    }
    print!("end ");
}
fn two(c: u32) {
    if let [x, ..] = mk(c) && let [D(1 | 2), .., y] = mk(c) && x.0 + y.0 > 3 {
        print!("in ");
    } else {
        print!("else ");
    }
    print!("end ");
}
fn three(c: u32) {
    let mut n = c;
    while let [D(0..=2), .., x] = mk(n) && n < 2 {
        print!("in{} ", x.0);
        n += 1;
    }
    print!("end ");
}
pub fn main() {
    for f in [one, two, three] {
        for c in 0..4 {
            print!("{c}: ");
            f(c);
            println!();
        }
    }
}
