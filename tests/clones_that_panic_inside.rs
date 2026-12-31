use std::collections::*; use std::rc::Rc; use std::hash::*;
type H = BuildHasherDefault<DefaultHasher>;
#[derive(PartialEq, Eq, PartialOrd, Ord, Hash)] struct K(u8, bool);
impl Drop for K { fn drop(&mut self) { println!("drop key {}", self.0) } }
impl Clone for K { fn clone(&self) -> Self { println!("clone key {}", self.0); if self.1 { panic!("no") } K(self.0 + 100, false) } }
#[derive(Clone, Debug)] struct D(u8);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0) } }
fn main() {
  let r = std::panic::catch_unwind(|| { let mut a = [1, 2]; a.clone_from_slice(&[1][..]); });
  println!("{:?}", r.unwrap_err().downcast_ref::<String>());
  let r = std::panic::catch_unwind(|| { let mut a = [String::new()]; a.clone_from_slice(&[][..]); });
  println!("{:?}", r.is_err());
  let r = std::panic::catch_unwind(|| { let mut a = [D(1), D(2)]; a.clone_from_slice(&[D(3)][..]); });
  println!("{:?}", r.is_err());
  let mut a = [D(1), D(2)]; a.clone_from_slice(&[D(3), D(4)]); println!("{a:?}");
  more(); let mut a = vec![D(1), D(2), D(5)]; a[1..].clone_from_slice(&[D(3), D(4)]); println!("{a:?}");
}
struct Loud(u8, bool);
impl Drop for Loud { fn drop(&mut self) { println!("drop {}", self.0) } }
impl Clone for Loud { fn clone(&self) -> Self { println!("clone {}", self.0); if self.1 { panic!("no") } Loud(self.0 + 100, false) } }
#[test] fn t() {}
fn l(n: u8) -> Loud { Loud(n, false) }
fn b(n: u8) -> Loud { Loud(n, true) }
fn tries<T: Clone>(what: &str, x: T) { println!("-- {what}"); let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let y = x.clone(); drop(y); })); println!("{}", r.is_err()); std::mem::forget(x); }
pub fn more() {
  let mut a = [l(1), l(2)]; a.clone_from(&[l(3), l(4)]);
  tries("vec", vec![l(1), l(2), b(3), l(4)]);
  tries("array", [l(1), l(2), b(3), l(4)]);
  tries("tuple", (l(1), l(2), b(3), l(4)));
  tries("vec of tuples", vec![(l(1), l(2)), (l(3), b(4))]);
  tries("vec of tuples", vec![(l(1), &0), (l(3), &1), (b(4), &2)]);
  tries("tuple with ref", (l(1), &3, l(2), b(3)));
  tries("btree", std::collections::BTreeMap::from([(1, l(1)), (2, l(2)), (3, b(3))]));
  tries("hash", std::collections::HashMap::<_, _>::from([(1, b(3))]));
  tries("range", l(1)..b(2));
  tries("range", b(1)..l(2));
  tries("option", Some((l(1), b(2))));
  tries("deque", std::collections::VecDeque::from([l(1), l(2), b(3)]));
  tries("list", std::collections::LinkedList::from([l(1), l(2), b(3)]));
  tries("box", vec![Box::new(l(1)), Box::new(b(2))].into_boxed_slice());
  tries("nested", vec![vec![l(1), l(2)], vec![l(3), b(4)]]);
  let r = &l(9); let q = Rc::new(l(8));
  tries("refs in vec", vec![(l(1), r), (l(3), r), (b(4), r)]);
  tries("refs in tuple", (l(1), r, l(2), b(3)));
  tries("refs in array", [Some((r, l(1))), Some((r, b(2)))]);
  tries("refs in btree", BTreeMap::from([(1, (l(1), r)), (2, (l(2), r)), (3, (b(3), r))]));
  tries("refs in hash", HashMap::<_, _>::from([(1, (b(3), r))]));
  tries("refs in range", (r, l(1))..(r, b(2)));
  tries("refs in deque", VecDeque::from([(r, l(1)), (r, b(2))]));
  tries("own keys", BTreeMap::from([(K(1, false), l(1)), (K(2, false), l(2)), (K(3, false), b(3)), (K(4, false), l(4))]));
  tries("own keys 2", BTreeMap::from([(K(1, false), l(1)), (K(2, false), l(2)), (K(3, true), l(3))]));
  tries("own keys 3", BTreeMap::from([(K(1, false), r), (K(2, false), r), (K(3, true), r)]));
  tries("own keys, hash", HashMap::<K, Loud>::from([(K(1, false), l(1))]));
  tries("own keys, hash 2", HashMap::<K, Loud>::from([(K(1, false), b(1))]));
  tries("own items", BTreeSet::from([K(1, false), K(2, false), K(3, true)]));
  tries("hasher", HashMap::<K, Loud, H>::from_iter([(K(1, false), l(1)), (K(2, false), b(2))]));
  tries("rc", (q.clone(), l(1), b(2))); println!("{}", Rc::strong_count(&q));
  let mut m = BTreeMap::from([(K(1, false), l(1))]); m.clone_from(&BTreeMap::from([(K(5, false), l(5)), (K(6, false), l(6))])); println!("{}", m.len());
  tries("nested", vec![(vec![l(1), l(2)], &1), (vec![l(3), b(4)], &2)]);
}
