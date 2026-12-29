// An Ord that goes by a derived PartialOrd.
use std::cmp::Ordering;
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)] struct F(f64); impl Eq for F {} impl Ord for F { fn cmp(&self, o: &Self) -> Ordering { self.partial_cmp(o).unwrap_or(Ordering::Equal) } }
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)] struct H { c: f64, n: usize } impl Eq for H {} impl Ord for H { fn cmp(&self, o: &Self) -> Ordering { o.partial_cmp(self).unwrap() } }
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)] enum E { A(f64), B } impl Eq for E {} impl Ord for E { fn cmp(&self, o: &Self) -> Ordering { PartialOrd::partial_cmp(self, o).unwrap() } }
fn main() { let mut v = vec![F(2.0), F(1.0)]; println!("{:?} {:?}", F(1.0).cmp(&F(2.0)), F(1.0) < F(2.0)); v.sort(); println!("{v:?} {:?}", v.iter().max());
  let mut h: std::collections::BinaryHeap<H> = [H { c: 2.0, n: 1 }, H { c: 1.0, n: 2 }].into(); println!("{:?} {}", h.pop(), H { c: 2.0, n: 1 } < H { c: 1.0, n: 1 }); println!("{:?}", E::A(1.0).cmp(&E::B)); println!("{:?}", Some(F(1.0)).cmp(&None)); println!("{:?}", (1, F(1.0)).max((1, F(3.0)))); }
