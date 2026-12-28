use std::cmp::Ordering;
use std::collections::*;
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd)]
struct A(i32, i32); // derived PartialOrd ascending, Ord reversed
impl Ord for A { fn cmp(&self, o: &A) -> Ordering { o.0.cmp(&self.0) } }
#[derive(Debug, Clone, Eq)]
struct E(i32, char);
impl PartialEq for E { fn eq(&self, o: &E) -> bool { self.0 == o.0 } }
impl PartialOrd for E { fn partial_cmp(&self, o: &E) -> Option<Ordering> { Some(self.cmp(o)) } }
impl Ord for E { fn cmp(&self, o: &E) -> Ordering { self.0.cmp(&o.0).reverse() } }
fn main() {
    let v = vec![A(1, 0), A(3, 0), A(2, 0)];
    let mut s = v.clone(); s.sort(); println!("{s:?}");
    let mut s = v.clone(); s.sort_unstable(); println!("{s:?}");
    let mut s = v.clone(); s.sort_by(|a, b| a.cmp(b)); println!("{s:?}");
    let mut s = v.clone(); s.sort_by_key(|a| a.clone()); println!("{s:?}");
    println!("{:?} {:?}", v.iter().max(), v.iter().min());
    println!("{:?} {:?} {:?}", v.is_sorted(), v[0] < v[1], v[0].cmp(&v[1]));
    println!("{:?}", v.iter().cloned().collect::<BTreeSet<_>>());
    let mut h: BinaryHeap<A> = v.iter().cloned().collect(); println!("{:?}", h.pop()); println!("{:?}", h.into_sorted_vec());
    println!("{:?}", v.binary_search(&A(3, 0)));
    println!("{:?} {:?}", std::cmp::max(A(1, 0), A(2, 0)), A(1, 0).clamp(A(0, 0), A(3, 0)));
    println!("{:?}", std::cmp::Reverse(A(1, 0)).cmp(&std::cmp::Reverse(A(2, 0))));
    println!("{:?}", v.iter().max_by_key(|a| (*a).clone()));
    println!("{:?}", v.iter().cmp(v.iter().rev()));
    let w = vec![E(2, 'a'), E(1, 'b'), E(3, 'c'), E(1, 'd')];
    let mut s = w.clone(); s.sort(); println!("{s:?}");
    println!("{:?} {:?} {:?}", w[0] < w[1], w[0] > w[1], w[0] <= w[1]);
    println!("{:?} {:?}", w.iter().max(), w.iter().cloned().max());
    println!("{:?} {:?}", E(1, 'x').max(E(2, 'y')), std::cmp::max(E(1, 'x'), E(2, 'y')));
    let mut m = BTreeMap::new(); for e in &w { m.insert(e.clone(), e.1); } println!("{m:?}");
    println!("{:?}", w.iter().position(|e| *e == E(1, 'z')));
    let mut d = w.clone(); d.sort_by_key(|e| e.0); d.dedup(); println!("{d:?} {}", d.contains(&E(3, 'q')));
    println!("{:?}", BinaryHeap::from(w).into_vec());
}
