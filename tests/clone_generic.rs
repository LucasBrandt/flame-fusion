use std::cell::Cell;
#[derive(Clone)] struct G<T>(T);
#[derive(Clone, Debug)] enum M<T> { One(T), Two { a: T, n: Vec<i32> }, Nil }
#[derive(Clone)] struct Deep<'a, T> { g: G<T>, r: Option<&'a T>, list: Vec<(String, &'a T)> }
fn twice<T: Clone>(x: &T) -> (T, T) { (x.clone(), x.clone()) }
fn main() {
    let c = Cell::new(1); let g = G(&c); let h = G(vec![1]); let i = G(Cell::new(5));
    let g2 = g.clone(); let mut h2 = h.clone(); let i2 = i.clone(); g2.0.set(2); h2.0.push(2); i2.0.set(6);
    println!("{} {:?} {:?} {}", c.get(), h.0, h2.0, i.0.get());
    let m = M::One(&c); if let M::One(x) = m.clone() { x.set(3) } println!("{:?}", m);
    let m = M::Two { a: vec![1], n: vec![2] }; let mut m2 = m.clone(); if let M::Two { a, n } = &mut m2 { a.push(9); n.push(9); } println!("{:?} {:?} {:?}", m, m2, M::<u8>::Nil.clone());
    let d = Deep { g: G(Cell::new(1)), r: Some(&c), list: vec![("x".to_string(), &c)] };
    let mut e = d.clone(); e.g.0.set(7); e.r.unwrap().set(8); e.list[0].0.push('y'); e.list[0].1.set(c.get() + 1);
    println!("{} {} {} {}", d.g.0.get(), c.get(), d.list[0].0, e.list[0].0);
    let (p, q) = twice(&&c); p.set(20); println!("{}", q.get());
    let (p, q) = twice(&c); p.set(21); println!("{} {}", q.get(), c.get());
    let (p, _) = twice(&vec![&c]); p[0].set(22); println!("{}", c.get());
}
