#[derive(Clone, Debug, PartialEq, PartialOrd)]
struct V(i32);
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct W(i32);
impl Iterator for V {
    type Item = i32;
    fn next(&mut self) -> Option<i32> {
        self.0 += 1;
        if self.0 > 5 {
            None
        } else {
            Some(self.0)
        }
    }
}
impl Iterator for W {
    type Item = i32;
    fn next(&mut self) -> Option<i32> {
        self.0 += 1;
        if self.0 > 5 {
            None
        } else {
            Some(self.0)
        }
    }
}
fn a() {
    let p = &V(1);
    println!("{:?} {:?} {:?}", p.eq(&p), p.partial_cmp(&&V(2)), p.lt(&V(2)));
    let q = V(1);
    println!("{:?} {:?}", (&q).ne(&q), q == q);
    println!("{:?}", q.eq(vec![2, 3, 4, 5]));
}
fn b() {
    let (p, q) = (&W(1), &W(2));
    println!("{:?} {:?} {:?} {:?}", p.min(q), p.clamp(q, q), p.max(&W(3)), p.cmp(q));
    let p = &mut W(1);
    println!("{:?}", p.lt(vec![9]));
    println!("{:?}", p);
    println!("{:?}", W(1).lt(vec![9]));
    let p = &&W(1);
    println!("{:?}", p.eq(&&W(1)));
}
fn c() {
    let p = [W(1), W(3)];
    println!("{:?}", p.iter().map(|w| w.partial_cmp(&&p[0])).collect::<Vec<_>>());
    println!("{:?}", p.iter().max_by(|a, b| a.cmp(b)));
}
fn main() {
    a();
    b();
    c();
}
