use std::cmp::Ordering;
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd)] struct M(i32);
impl Ord for M { fn cmp(&self, o: &M) -> Ordering { self.0.cmp(&o.0) }
 fn max(self, o: M) -> M { println!("max {} {}", self.0, o.0); M(self.0 + o.0) }
 fn min(self, o: M) -> M { println!("min {} {}", self.0, o.0); M(self.0 - o.0) }
 fn clamp(self, a: M, b: M) -> M { println!("clamp"); M(self.0 + a.0 + b.0) } }
fn gmax<T: Ord>(a: T, b: T) -> T { a.max(b) }
fn gclamp<T: Ord + Copy>(a: T, b: T) -> T { a.clamp(b, b) }
#[derive(Debug, Clone)] struct P(i32);
impl PartialEq for P { fn eq(&self, o: &P) -> bool { println!("eq"); self.0 == o.0 } fn ne(&self, o: &P) -> bool { println!("ne"); self.0 == o.0 } }
impl PartialOrd for P { fn partial_cmp(&self, o: &P) -> Option<Ordering> { println!("pc"); self.0.partial_cmp(&o.0) }
 fn lt(&self, o: &P) -> bool { println!("lt"); self.0 > o.0 } fn le(&self, _: &P) -> bool { println!("le"); false } fn gt(&self, _: &P) -> bool { println!("gt"); true } fn ge(&self, _: &P) -> bool { println!("ge"); true } }
fn glt<T: PartialOrd>(a: &T, b: &T) -> (bool, bool, bool, bool, bool) { (a < b, a <= b, a > b, a >= b, a != b) }
struct C(Vec<i32>);
impl Clone for C { fn clone(&self) -> C { println!("clone"); C(self.0.clone()) } fn clone_from(&mut self, o: &C) { println!("clone_from"); self.0.clone_from(&o.0); self.0.push(99) } }
#[derive(Clone)] struct W { c: C, n: i32 }
#[derive(Clone, Copy, Debug)] struct Q(f64);
impl PartialEq for Q { fn eq(&self, _: &Q) -> bool { false } fn ne(&self, _: &Q) -> bool { false } }
#[derive(Debug, Clone, PartialEq, PartialOrd)] struct In { p: P, k: i32 }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] struct Z(i32);
impl PartialOrd for Z { fn partial_cmp(&self, o: &Z) -> Option<Ordering> { Some(self.cmp(o)) } fn lt(&self, o: &Z) -> bool { println!("zlt"); self.0 < o.0 } }
impl Ord for Z { fn cmp(&self, o: &Z) -> Ordering { self.0.cmp(&o.0) } }
fn main() {
 println!("{:?} {:?} {:?}", M(1).max(M(2)), M(1).min(M(2)), M(1).clamp(M(2), M(3)));
 println!("{:?} {:?} {:?}", std::cmp::max(M(1), M(2)), std::cmp::min(M(1), M(2)), Ord::max(M(4), M(5)));
 println!("{:?} {:?} {:?}", gmax(M(1), M(2)), gclamp(M(1), M(2)), [M(1), M(3), M(2)].iter().max());
 println!("{:?} {:?}", Some(M(1)).max(Some(M(2))), (M(1), 2).max((M(1), 3)));
 println!("{:?}", [M(1), M(3), M(2)].into_iter().reduce(M::max)); println!("{:?}", [M(1), M(3)].into_iter().fold(M(0), Ord::max));
 println!("{:?}", [M(1), M(3)].into_iter().reduce(std::cmp::max));
 println!("{:?}", glt(&P(1), &P(2))); println!("{} {}", P(1) == P(1), P(1) != P(1)); println!("{}", P(1) < P(2));
 println!("{:?}", glt(&[P(1)], &[P(2)])); println!("{:?}", glt(&vec![P(1)], &vec![P(2)])); println!("{:?}", glt(&Some(P(1)), &Some(P(2)))); println!("{:?}", glt(&(P(1), 1), &(P(2), 1)));
 println!("{:?}", glt(&(1, P(1)), &(1, P(2)))); println!("{:?}", glt(&Box::new(P(1)), &Box::new(P(2)))); println!("{:?}", glt(&&P(1), &&P(2))); println!("{:?}", glt(&In { p: P(1), k: 1 }, &In { p: P(2), k: 1 }));
 println!("{:?}", glt(&std::rc::Rc::new(P(1)), &std::rc::Rc::new(P(2)))); println!("{:?}", glt(&std::cell::RefCell::new(P(1)), &std::cell::RefCell::new(P(2)))); println!("{:?}", glt(&std::cmp::Reverse(P(1)), &std::cmp::Reverse(P(2))));
 println!("{} {}", [P(1), P(2)].iter().is_sorted(), [P(1)].iter().lt([P(2)].iter())); println!("{}", [P(1), P(2)].iter().ne([P(1), P(3)].iter()));
 println!("{:?}", [P(3), P(2)].is_sorted()); println!("{}", (P(1)..P(3)).contains(&P(2)));
 let (mut a, b) = (C(vec![1]), C(vec![2])); a.clone_from(&b); println!("{:?}", a.0); let mut v = vec![C(vec![1]), C(vec![2])]; let w = vec![C(vec![3])]; v.clone_from(&w); println!("{} {:?}", v.len(), v[0].0);
 let mut o = Some(C(vec![5])); o.clone_from(&Some(C(vec![6]))); println!("{:?}", o.unwrap().0); let mut b1 = Box::new(C(vec![5])); b1.clone_from(&Box::new(C(vec![6]))); println!("{:?}", b1.0);
 let mut w1 = W { c: C(vec![1]), n: 1 }; w1.clone_from(&W { c: C(vec![2]), n: 3 }); println!("{:?} {}", w1.c.0, w1.n); v.clone_from_slice(&w); println!("{:?}", v[0].0);
 let mut ar = [C(vec![1]), C(vec![2])]; ar.clone_from(&[C(vec![3]), C(vec![4])]); println!("{:?}", ar[1].0);
 println!("{} {}", Q(1.0) == Q(1.0), Q(1.0) != Q(1.0)); println!("{} {}", vec![Q(1.0)] != vec![Q(1.0)], Some(Q(1.0)) != Some(Q(1.0)));
 println!("{:?}", glt(&Z(1), &Z(2))); let mut zs = vec![Z(3), Z(1), Z(2)]; zs.sort(); println!("{zs:?}"); zs.sort_unstable(); println!("{:?} {:?}", zs, zs.iter().max()); println!("{:?}", zs.binary_search(&Z(2)));
 let mut h: std::collections::BinaryHeap<Z> = zs.iter().copied().collect(); h.push(Z(9)); println!("{:?}", h.pop()); println!("{:?}", h.into_sorted_vec()); println!("{:?}", Z(1).clamp(Z(2), Z(3)));
 assert_ne!(P(1), P(2));
}
