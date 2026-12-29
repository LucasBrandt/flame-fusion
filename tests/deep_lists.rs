#[derive(Clone, PartialEq, Debug, PartialOrd, Hash)]
struct L {
    v: i32,
    next: Option<Box<L>>,
}
fn main() {
    let mut l = None;
    for i in 0..6000 {
        l = Some(Box::new(L { v: i, next: l }));
    }
    println!("built");
    let m = l.clone();
    println!("{}", l == m);
    println!("{:?}", l < m);
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    l.hash(&mut h);
    println!("{}", h.finish() != 0);
    println!("{}", format!("{:?}", l).len());
}
