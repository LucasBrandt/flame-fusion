// The same, where values have drops, live in enums, sit behind cells, and are generic.
use std::cmp::*; use std::collections::*; use std::rc::Rc; use std::cell::RefCell;
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)] struct D(i32);
impl Drop for D { fn drop(&mut self) { println!("  drop {}", self.0) } }
impl Clone for D { fn clone(&self) -> D { println!("  clone {}", self.0); D(self.0 + 100) } fn clone_from(&mut self, o: &D) { println!("  from {} {}", self.0, o.0); self.0 = o.0; } }
#[derive(Debug)] enum E { A(i32), B } impl Clone for E { fn clone(&self) -> E { println!("  eclone"); match self { E::A(n) => E::A(*n), E::B => E::B } } fn clone_from(&mut self, o: &E) { println!("  efrom"); *self = match o { E::A(n) => E::A(n + 1), E::B => E::B } } }
#[derive(Debug, PartialEq, Eq, Clone, Copy)] enum L { Lo, Hi(i32) }
impl PartialOrd for L { fn partial_cmp(&self, o: &L) -> Option<Ordering> { Some(self.cmp(o)) } fn lt(&self, o: &L) -> bool { println!("  lt {self:?} {o:?}"); self.cmp(o) == Ordering::Less } fn le(&self, o: &L) -> bool { println!("  le {self:?} {o:?}"); self.cmp(o) != Ordering::Greater } fn ge(&self, o: &L) -> bool { println!("  ge {self:?} {o:?}"); self.cmp(o) != Ordering::Less } }
impl Ord for L { fn cmp(&self, o: &L) -> Ordering { match (self, o) { (L::Lo, L::Lo) => Ordering::Equal, (L::Lo, _) => Ordering::Less, (_, L::Lo) => Ordering::Greater, (L::Hi(a), L::Hi(b)) => a.cmp(b) } } }
fn upd<T: Clone>(a: &mut T, b: &T) { a.clone_from(b) }
#[derive(PartialEq, Clone, Copy, Debug)] struct X(i32);
impl PartialEq<i32> for X { fn eq(&self, o: &i32) -> bool { println!("  xeq"); self.0 == *o } fn ne(&self, o: &i32) -> bool { println!("  xne"); self.0 != *o } }
impl PartialOrd<i32> for X { fn partial_cmp(&self, o: &i32) -> Option<Ordering> { println!("  xpc"); self.0.partial_cmp(o) } fn gt(&self, o: &i32) -> bool { println!("  xgt"); self.0 > *o } }
fn main() {
 let mut v = vec![D(1), D(2), D(3)]; println!("shrink"); v.clone_from(&vec![D(4), D(5)]); println!("{v:?} grow"); v.clone_from(&vec![D(6), D(7), D(8)]); println!("{v:?}");
 let mut o = Some(D(1)); println!("some"); o.clone_from(&Some(D(2))); println!("none"); o.clone_from(&None); println!("some"); o.clone_from(&Some(D(3))); println!("{o:?}");
 let mut r: Result<D, i32> = Ok(D(1)); println!("ok"); r.clone_from(&Ok(D(2))); println!("err"); r.clone_from(&Err(1)); println!("{r:?}");
 let mut q = VecDeque::from([D(1)]); println!("deque"); q.clone_from(&VecDeque::from([D(2), D(3)])); println!("{q:?}");
 let mut q = LinkedList::from([D(1)]); println!("list"); q.clone_from(&LinkedList::from([D(2), D(3)])); println!("{q:?}");
 let mut m = BTreeMap::from([(1, D(1))]); println!("map"); m.clone_from(&BTreeMap::from([(1, D(2))])); println!("{m:?}");
 let mut t = (D(1), 2); println!("tuple"); t.clone_from(&(D(3), 4)); println!("{t:?}");
 let mut b = Box::new(D(1)); println!("box"); b.clone_from(&Box::new(D(2))); println!("{b:?}");
 let mut c = RefCell::new(D(1)); println!("cell"); c.clone_from(&RefCell::new(D(2))); println!("{c:?}");
 let mut c = Rc::new(D(1)); println!("rc"); c.clone_from(&Rc::new(D(2))); println!("{c:?}");
 let mut c = [[D(1)], [D(2)]]; println!("arrays"); c.clone_from(&[[D(3)], [D(4)]]); println!("{c:?}");
 let mut e = E::A(1); println!("enum"); e.clone_from(&E::A(5)); println!("{e:?}"); upd(&mut e, &E::B); println!("{e:?}"); let mut ev = vec![E::B, E::A(2)]; upd(&mut ev, &vec![E::A(1), E::B, E::B]); println!("{ev:?}"); upd(&mut ev[0], &E::A(8)); println!("{ev:?}");
 let mut d = D(1); println!("generic"); upd(&mut d, &D(2)); println!("{d:?}"); D::clone_from(&mut d, &D(9)); Clone::clone_from(&mut d, &D(10)); println!("{d:?}"); upd(&mut v, &vec![D(0)]); println!("end");
 let mut ls = vec![L::Hi(3), L::Lo, L::Hi(1), L::Hi(2)]; println!("sort"); ls.sort(); println!("{ls:?}"); println!("max {:?}", ls.iter().copied().max()); println!("min_by_key {:?}", ls.iter().min_by_key(|l| **l)); println!("sorted {}", ls.is_sorted()); println!("sorted {}", ls.iter().is_sorted_by_key(|l| *l));
 println!("by key"); ls.sort_by_key(|l| Reverse(*l)); println!("{ls:?}"); println!("cached"); ls.sort_by_cached_key(|l| *l); println!("{ls:?}"); println!("unstable"); ls.sort_unstable(); println!("{ls:?}");
 println!("heap"); let mut h = BinaryHeap::from(ls.clone()); println!("{:?}", h.pop()); h.push(L::Hi(7)); println!("{:?}", h.into_sorted_vec()); println!("select"); let s = *ls.select_nth_unstable(1).1; println!("{s:?}");
 println!("btree"); let mut bt = BTreeSet::new(); for l in &ls { bt.insert(*l); } println!("{:?}", bt); let bt: BTreeSet<L> = ls.iter().copied().collect(); println!("{:?} {:?}", bt.range(L::Hi(1)..).count(), bt.contains(&L::Lo));
 println!("contains {} {}", (L::Lo..L::Hi(3)).contains(&L::Hi(2)), (L::Lo..=L::Hi(3)).contains(&L::Hi(5))); println!("empty {} {}", (L::Lo..L::Lo).is_empty(), (L::Lo..=L::Lo).is_empty());
 println!("clamp {:?}", L::Hi(4).clamp(L::Lo, L::Hi(2))); println!("max {:?} {:?}", max(L::Lo, L::Hi(1)), min(Some(L::Lo), None)); println!("{:?}", max_by_key(L::Lo, L::Hi(2), |x| *x)); println!("{:?}", [(L::Lo, 1), (L::Lo, 0)].iter().max());
 println!("foreign {} {} {} {}", X(1) == 1, X(1) != 1, X(1) < 1, X(1) > 0); println!("{}", X(1) != X(1));
 println!("bin {:?} {:?}", ls.binary_search(&L::Hi(2)).is_ok(), ls.partition_point(|x| *x < L::Hi(1)));
}
