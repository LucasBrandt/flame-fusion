// Variables of one name, of which the second is never reached.
struct D(u32);
impl Drop for D { fn drop(&mut self) { print!("d{} ", self.0); } }
struct S { n: u32, t: (u32, D) }
fn ms(n: u32) -> S { S { n, t: (n, D(n)) } }
pub fn main() {
    let mut v = ms(20);
    if let S { n: 20, t } = &mut v { t.0 += 1; }
    if v.n > 50 && let S { t, .. } = ms(19) { print!("{} ", t.0); }
    print!("end ");  more();
}
fn more() {
    for i in 0..4 {
        let mut v = ms(30 + i);
        let S { t, .. } = &mut v; t.0 += 1;
        if i > 1 && let S { t, n } = ms(40 + i) && n > 42 && let (_, d) = t { print!("in{} ", d.0); }
        match i { x if x > 2 && let S { t, .. } = ms(50) => print!("m{} ", t.0), _ => {} }
        while v.n > 60 && let S { t, .. } = ms(1) { print!("{} ", t.0); }
    }
}
