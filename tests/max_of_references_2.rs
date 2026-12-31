// Ord::max as a function: of references it is not the max that the type has.
use std::cmp::Ordering;
#[derive(Debug, PartialEq, Eq, Clone, Copy)] struct K(i32);
impl PartialOrd for K { fn partial_cmp(&self, o: &K) -> Option<Ordering> { Some(self.cmp(o)) } }
impl Ord for K { fn cmp(&self, o: &K) -> Ordering { self.0.cmp(&o.0) } fn max(self, _: K) -> K { K(100) } }
fn main() {
    let v = [K(1), K(3), K(2)];
    println!("{:?}", v.iter().reduce(Ord::max));
    println!("{:?}", v.iter().copied().reduce(Ord::max));
    println!("{:?}", v.iter().reduce(std::cmp::max));
    println!("{:?}", v.iter().copied().reduce(K::max));
    let f: fn(&'static K, &'static K) -> &'static K = Ord::max; println!("{:?}", f(&K(1), &K(2)));
    let g = <&K as Ord>::max; println!("{:?}", g(&v[0], &v[1]));
    println!("{:?}", v.iter().fold(&v[0], Ord::max));
}
