use std::panic::{catch_unwind, AssertUnwindSafe as A}; use std::collections::*; use std::hash::*; use std::cell::Cell;
#[derive(Debug, Clone)] struct D(i32);
impl Drop for D { fn drop(&mut self) { println!("  drop {}", self.0) } }
thread_local!(static BAD: Cell<i32> = Cell::new(0));
fn bad() { BAD.with(|b| { b.set(b.get() - 1); if b.get() == 0 { panic!("bad") } }) }
#[derive(Debug, Clone)] struct K(i32);
impl Drop for K { fn drop(&mut self) { println!("  dropk {}", self.0) } }
impl Hash for K { fn hash<H: Hasher>(&self, h: &mut H) { bad(); self.0.hash(h) } }
impl PartialEq for K { fn eq(&self, o: &K) -> bool { bad(); self.0 == o.0 } } impl Eq for K {}
impl PartialOrd for K { fn partial_cmp(&self, o: &K) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } }
impl Ord for K { fn cmp(&self, o: &K) -> std::cmp::Ordering { bad(); self.0.cmp(&o.0) } }
fn t<R>(n: &str, f: impl FnOnce() -> R) { println!("{n}"); BAD.with(|b| b.set(-1)); let r = catch_unwind(A(f)); println!("  -> {}", r.is_err()); BAD.with(|b| b.set(-1)); drop(r); }
fn arm(n: i32) { BAD.with(|b| b.set(n)) }
fn main() {
 std::panic::set_hook(Box::new(|_| {}));
 let mk = || vec![D(1), D(2)]; let dq = || VecDeque::from([D(1), D(2)]);
 t("insert", || { let mut v = mk(); v.insert(5, D(9)); });
 t("remove", || { let mut v = mk(); v.remove(5); });
 t("swap_remove", || { let mut v = mk(); v.swap_remove(5); });
 t("split_off", || { let mut v = mk(); v.split_off(5); });
 t("drain", || { let mut v = mk(); v.drain(1..5); });
 t("splice", || { let mut v = mk(); v.splice(1..5, [D(7), D(8)]); });
 t("splice2", || { let mut v = mk(); v.splice(1..5, vec![D(7), D(8)]); });
 t("index", || { let mut v = mk(); v[7] = D(9); });
 t("truncate", || { let mut v = mk(); v.truncate(1); println!("  t"); });
 t("dq insert", || { let mut v = dq(); v.insert(5, D(9)); });
 t("dq index", || { let mut v = dq(); v[7] = D(9); });
 t("dq swap", || { let mut v = dq(); v.swap(0, 7); });
 t("dq remove", || { let mut v = dq(); println!("  {:?}", v.remove(7).is_none()); });
 t("fill", || { let mut v = mk(); v[1..5].fill(D(4)); });
 t("fill2", || { let mut v = mk(); v.fill(D(4)); });
 t("resize", || { let mut v = mk(); v.resize(4, D(4)); println!("  r"); v.resize(1, D(5)); println!("  r"); });
 t("resize_with", || { let mut v = mk(); let mut n = 0; v.resize_with(4, || { n += 1; if n == 2 { panic!() } D(n + 10) }); });
 t("push", || { let mut v = mk(); v.push({ if v.len() == 2 { panic!() } D(3) }); });
 t("hm insert hash", || { let mut m = HashMap::new(); m.insert(K(1), D(1)); arm(1); m.insert(K(2), D(2)); });
 t("hm insert eq", || { let mut m = HashMap::new(); m.insert(K(1), D(1)); arm(2); m.insert(K(1), D(2)); });
 t("hm entry", || { let mut m = HashMap::new(); m.insert(K(1), D(1)); arm(1); m.entry(K(2)).or_insert(D(2)); });
 t("hm entry eq", || { let mut m = HashMap::new(); m.insert(K(1), D(1)); arm(2); m.entry(K(1)).or_insert(D(2)); });
 t("hm entry occupied", || { let mut m = HashMap::new(); m.insert(K(1), D(1)); m.entry(K(1)).or_insert(D(2)); println!("  x"); });
 t("hm same", || { let mut m = HashMap::new(); m.insert(K(1), D(1)); m.insert(K(1), D(2)); println!("  x"); });
 t("hm get", || { let mut m = HashMap::new(); m.insert(K(1), D(1)); arm(1); m.get(&K(1)).is_some(); });
 t("hm remove", || { let mut m = HashMap::new(); m.insert(K(1), D(1)); arm(1); m.remove(&K(1)); });
 t("hm or_insert_with", || { let mut m = HashMap::new(); m.insert(K(1), D(1)); m.entry(K(2)).or_insert_with(|| panic!()); });
 t("hs insert", || { let mut m = HashSet::new(); m.insert(K(1)); arm(1); m.insert(K(2)); });
 t("hs same", || { let mut m = HashSet::new(); m.insert(K(1)); m.insert(K(1)); println!("  x"); });
 t("hs replace", || { let mut m = HashSet::new(); m.insert(K(1)); m.replace(K(1)); println!("  x"); });
 t("hs collect", || { arm(2); let m: HashSet<K> = vec![K(1), K(2), K(3)].into_iter().collect(); m.len(); });
 t("hm collect", || { arm(2); let m: HashMap<K, D> = vec![(K(1), D(1)), (K(2), D(2)), (K(3), D(3))].into_iter().collect(); m.len(); });
 t("bt insert", || { let mut m = BTreeMap::new(); m.insert(K(1), D(1)); arm(1); m.insert(K(2), D(2)); });
 t("bt same", || { let mut m = BTreeMap::new(); m.insert(K(1), D(1)); m.insert(K(1), D(2)); println!("  x"); });
 t("bs insert", || { let mut m = BTreeSet::new(); m.insert(K(1)); arm(1); m.insert(K(2)); });
 t("bs same", || { let mut m = BTreeSet::new(); m.insert(K(1)); m.insert(K(1)); println!("  x"); });
 t("heap push", || { let mut m = BinaryHeap::new(); m.push(K(1)); arm(1); m.push(K(2)); });
 t("sort", || { let mut m = vec![K(3), K(2), K(1)]; arm(2); m.sort(); });
 t("contains", || { let m = vec![K(3), K(2), K(1)]; arm(2); m.contains(&K(1)); });
 t("list split", || { let mut m = LinkedList::from([D(1)]); m.split_off(5); });
 t("array map", || { let mut n = 0; [D(1), D(2), D(3)].map(|d| { n += 1; if n == 2 { panic!() } D(d.0 + 10) }); });
 t("from_fn", || { let _x: [D; 3] = std::array::from_fn(|i| { if i == 2 { panic!() } D(i as i32) }); });
 t("retain", || { let mut v = vec![D(1), D(2), D(3), D(4)]; v.retain(|d| { if d.0 == 3 { panic!() } d.0 != 1 }); });
 t("dedup", || { let mut v = vec![K(1), K(1), K(2), K(3)]; arm(2); v.dedup(); });
 t("extend", || { let mut v = vec![D(1)]; v.extend((2..5).map(|i| { if i == 4 { panic!() } D(i) })); });
 t("collect", || { let v: Vec<D> = (2..5).map(|i| { if i == 4 { panic!() } D(i) }).collect(); v.len(); });
 t("clone", || { let v = vec![D(1), D(2)]; let w = v.clone(); println!("  c"); drop(v); w.len(); });
 t("tuple", || { let _t = (D(1), { if true { panic!() } D(2) }); });
 t("struct", || { struct P { _a: D, _b: D } let _t = P { _b: D(1), _a: { if true { panic!() } D(2) } }; });
 t("vec!", || { let _t = vec![D(1), D(2), { if true { panic!() } D(3) }]; });
 t("args", || { fn f(_a: D, _b: D) {} f(D(1), { if true { panic!() } D(2) }); });
 t("remove str", || { let mut s = String::from("ab"); s.remove(4); });
 t("chain", || { D(1).0 + D(2).0 + if true { panic!() } else { 1 } });
}
