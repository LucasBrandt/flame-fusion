use std::borrow::Borrow; use std::collections::*; use std::cmp::Ordering;
#[derive(Debug, PartialEq, Eq)] struct Q(i32); #[derive(Debug, PartialEq, Eq, PartialOrd, Ord)] struct K { q: Q, t: u8 }
impl Ord for Q { fn cmp(&self, o: &Q) -> Ordering { print!("{}?{} ", self.0, o.0); self.0.cmp(&o.0) } } impl PartialOrd for Q { fn partial_cmp(&self, o: &Q) -> Option<Ordering> { Some(self.cmp(o)) } } impl Borrow<Q> for K { fn borrow(&self) -> &Q { &self.q } }
fn main() { let mut m = BTreeMap::new(); let mut s = BTreeSet::new(); for i in 0..14 { m.insert(K { q: Q(i * 2), t: 0 }, i); s.insert(K { q: Q(i), t: 1 }); } println!();
 println!("{:?} {:?}", m.get(&Q(6)), m.get(&Q(7))); println!("{}", m.contains_key(&Q(20))); println!("{:?}", m.remove(&Q(8))); println!("{:?}", m.remove(&Q(9))); println!("{}", m[&Q(26)]); *m.get_mut(&Q(4)).unwrap() += 1; println!("{:?} {:?}", s.get(&Q(3)), s.contains(&Q(33))); println!("{:?} {:?}", s.take(&Q(3)), s.remove(&Q(3))); println!("{:?}", m.get_key_value(&Q(4))); println!("{:?}", m.remove_entry(&Q(0)));
 let mut e: BTreeMap<K, i32> = BTreeMap::new(); println!("{:?}", e.get(&Q(1))); println!("{:?}", e.remove(&Q(1)));
 let mut t: BTreeMap<(Q, i32), Vec<i32>> = BTreeMap::new(); for i in 0..6 { t.entry((Q(i % 3), i)).or_default().push(i); } println!("{t:?}"); let v: Vec<_> = t.into_iter().map(|((q, _), v)| (q, v)).collect(); println!("{v:?}"); }
