use std::collections::*;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::rc::Rc;
use std::sync::Arc;
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
struct D(u32);
impl Drop for D { fn drop(&mut self) { print!("d{} ", self.0); } }
struct W(u32, u32);
impl Drop for W { fn drop(&mut self) { print!("w{} ", self.0); } }
struct K(u32, String);
impl PartialEq for K { fn eq(&self, o: &K) -> bool { self.0 == o.0 } }
impl Eq for K {}
impl PartialOrd for K { fn partial_cmp(&self, o: &K) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } }
impl Ord for K { fn cmp(&self, o: &K) -> std::cmp::Ordering { self.0.cmp(&o.0) } }
impl std::hash::Hash for K { fn hash<H: std::hash::Hasher>(&self, h: &mut H) { self.0.hash(h) } }
impl Drop for K { fn drop(&mut self) { print!("k{}{} ", self.0, self.1); } }
fn v(n: u32) -> Vec<D> { (0..n).map(D).collect() }
fn boom(x: D, at: u32) -> D { if x.0 == at { panic!("boom") } D(x.0 + 100) }
fn w(x: D, at: u32) -> W { let y = boom(x, at); W(y.0, 0) }
fn t(name: &str, f: impl FnOnce()) {
    print!("{name}: ");
    let r = catch_unwind(AssertUnwindSafe(f));
    println!("{}", if r.is_err() { "caught" } else { "fine" });
}
fn all<T>(it: impl Iterator<Item = T>) -> Vec<T> { it.collect() }
fn all_of<T, C: FromIterator<T>, I: IntoIterator<Item = T>>(it: I) -> C { it.into_iter().collect() }
fn from_all<T, C: FromIterator<T>, I: IntoIterator<Item = T>>(it: I) -> C { C::from_iter(it) }
fn give() -> impl Iterator<Item = D> { v(5).into_iter() }
fn boxed(big: bool) -> Box<dyn Iterator<Item = W>> { if big { Box::new(v(5).into_iter().map(|x| w(x, 2))) } else { Box::new(vec![W(0, 0), W(1, 0), W(2, 0)].into_iter().map(|x| if x.0 == 2 { panic!() } else { W(x.0 + 200, 1) })) } }
enum E { A(D), B(u8) }
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    t("opaque same", || { all(v(5).into_iter().map(|x| boom(x, 2))); });
    t("opaque larger", || { all(v(5).into_iter().map(|x| w(x, 2))); });
    t("opaque arr", || { all([D(0), D(1), D(2), D(3)].into_iter().map(|x| boom(x, 2))); });
    t("generic vec", || { all_of::<_, Vec<_>, _>(v(5).into_iter().map(|x| boom(x, 2))); });
    t("generic larger", || { all_of::<_, Vec<_>, _>(v(5).into_iter().map(|x| w(x, 2))); });
    t("generic list", || { all_of::<_, LinkedList<_>, _>(v(5).into_iter().map(|x| boom(x, 2))); });
    t("generic set", || { all_of::<_, BTreeSet<_>, _>(v(5).into_iter().map(|x| boom(x, 2))); });
    t("from generic", || { from_all::<_, Vec<_>, _>(v(5).into_iter().map(|x| w(x, 2))); });
    t("from_iter", || { let _ = Vec::from_iter(v(5).into_iter().map(|x| w(x, 2))); });
    t("from_iter same", || { let _ = Vec::from_iter(v(5).into_iter().map(|x| boom(x, 2))); });
    t("from_iter box", || { let _ = Vec::from_iter(v(5).into_iter().map(|x| Box::new(boom(x, 2)))); });
    t("give", || { let _: Vec<D> = give().map(|x| boom(x, 2)).collect(); });
    t("give larger", || { let _: Vec<W> = give().map(|x| w(x, 2)).collect(); });
    t("dyn", || { let _: Vec<W> = boxed(true).collect(); });
    t("dyn same", || { let _: Vec<W> = boxed(false).collect(); });
    t("var", || { let it = v(5).into_iter(); let _: Vec<W> = it.map(|x| w(x, 2)).collect(); });
    t("boxes", || { let _: Vec<Box<D>> = v(5).into_iter().map(|x| Box::new(boom(x, 2))).collect(); });
    t("boxes to boxes", || { let b: Vec<Box<D>> = v(5).into_iter().map(Box::new).collect(); let _: Vec<Rc<D>> = b.into_iter().map(|x| Rc::new(boom(*x, 2))).collect(); });
    t("boxes to arcs", || { let b: Vec<Box<D>> = v(5).into_iter().map(Box::new).collect(); let _: Vec<Arc<W>> = b.into_iter().map(|x| Arc::new(w(*x, 2))).collect(); });
    t("boxes to pairs", || { let b: Vec<Box<D>> = v(5).into_iter().map(Box::new).collect(); let _: Vec<W> = b.into_iter().map(|x| w(*x, 2)).collect(); });
    t("options", || { let _: Vec<Option<D>> = v(5).into_iter().map(|x| Some(boom(x, 2))).collect(); });
    t("from options", || { let b: Vec<Option<D>> = v(5).into_iter().map(Some).collect(); let _: Vec<D> = b.into_iter().map(|x| boom(x.unwrap(), 2)).collect(); });
    t("enums", || { let _: Vec<E> = v(5).into_iter().map(|x| E::A(boom(x, 2))).collect(); });
    t("enums back", || { let b: Vec<E> = v(5).into_iter().map(|x| E::A(x)).collect(); let _: Vec<W> = b.into_iter().map(|x| match x { E::A(d) => w(d, 2), E::B(n) => W(n as u32, 0) }).collect(); });
    t("heap", || { let h: BinaryHeap<D> = v(5).into_iter().collect(); let _: Vec<D> = h.into_iter().map(|x| boom(x, 2)).collect(); });
    t("heap larger", || { let h: BinaryHeap<D> = v(5).into_iter().collect(); let _: Vec<W> = h.into_iter().map(|x| w(x, 2)).collect(); });
    t("set", || { let h: BTreeSet<D> = v(5).into_iter().collect(); let _: Vec<D> = h.into_iter().map(|x| boom(x, 2)).collect(); });
    t("arrays flat", || { let _: Vec<D> = vec![[D(0), D(1)], [D(2), D(3)], [D(4), D(5)]].into_iter().flatten().map(|x| boom(x, 2)).collect(); });
    t("opts flat", || { let _: Vec<D> = v(5).into_iter().map(Some).flatten().map(|x| boom(x, 2)).collect(); });
    t("fuse", || { let _: Vec<D> = v(5).into_iter().fuse().map(|x| boom(x, 2)).collect(); });
    t("step_by", || { let _: Vec<D> = v(5).into_iter().step_by(2).map(|x| boom(x, 2)).collect(); });
    t("inspect", || { let _: Vec<D> = v(5).into_iter().inspect(|x| if x.0 == 3 { panic!() }).collect(); });
    t("skip_while", || { let _: Vec<D> = v(5).into_iter().skip_while(|x| x.0 < 1).map(|x| boom(x, 3)).collect(); });
    t("take_while", || { let _: Vec<W> = v(5).into_iter().take_while(|x| x.0 < 4).map(|x| w(x, 3)).collect(); });
    t("cycle", || { let _: Vec<D> = v(2).into_iter().cycle().take(5).enumerate().map(|(i, x)| if i == 3 { panic!() } else { x }).collect(); });
    t("chunks", || { let _: Vec<Vec<D>> = v(5).chunks(2).map(|c| if c[0].0 == 2 { panic!() } else { c.to_vec() }).collect(); });
    t("rc larger", || { let _: Arc<[W]> = v(5).into_iter().map(|x| w(x, 2)).collect(); });
    t("rc filter larger", || { let _: Arc<[W]> = v(5).into_iter().filter(|_| true).map(|x| w(x, 2)).collect(); });
    t("res larger", || { let _: Result<Vec<W>, D> = v(5).into_iter().map(|x| Ok(w(x, 2))).collect(); });
    t("res err", || { let _: Result<Vec<W>, D> = v(5).into_iter().map(|x| if x.0 == 2 { Err(x) } else { Ok(w(x, 9)) }).collect(); });
    t("opt list", || { let _: Option<LinkedList<D>> = v(5).into_iter().map(|x| Some(boom(x, 2))).collect(); });
    t("opt opt", || { let _: Option<Option<Vec<W>>> = v(5).into_iter().map(|x| Some(Some(w(x, 2)))).collect(); });
    t("unzip maps", || { let _: (BTreeMap<u32, D>, BTreeSet<K>) = v(5).into_iter().map(|x| ((x.0 % 2, D(x.0 + 10)), K(x.0 % 2, boom(x, 3).0.to_string()))).unzip(); });
    t("unzip maps fine", || { let _: (BTreeMap<u32, D>, BTreeSet<K>) = v(4).into_iter().map(|x| ((x.0 % 2, D(x.0 + 10)), K(x.0 % 2, boom(x, 9).0.to_string()))).unzip(); });
    t("unzip hash", || { let _: (HashMap<u32, D>, HashSet<K>) = v(4).into_iter().map(|x| ((0, D(x.0 + 10)), K(0, boom(x, 9).0.to_string()))).unzip(); });
    t("extend pair maps", || { let mut p: (BTreeMap<u32, D>, BTreeSet<K>) = Default::default(); p.extend(v(5).into_iter().map(|x| ((x.0 % 2, D(x.0 + 10)), K(x.0 % 2, boom(x, 4).0.to_string())))); });
    t("extend hash", || { let mut p: (HashMap<u32, D>, HashSet<K>) = Default::default(); p.extend(v(5).into_iter().map(|x| ((0, D(x.0 + 10)), K(0, boom(x, 4).0.to_string())))); });
    t("extend heaps", || { let mut p: (BinaryHeap<D>, VecDeque<D>) = Default::default(); p.extend(v(5).into_iter().map(|x| (D(x.0 + 10), boom(x, 4)))); });
    t("hashset dup", || { let mut p: HashSet<K> = HashSet::new(); p.extend((0..4).map(|x| K(0, x.to_string()))); print!("| "); });
    t("btreeset dup", || { let mut p: BTreeSet<K> = BTreeSet::new(); p.extend((0..4).map(|x| K(0, x.to_string()))); print!("| "); });
    t("btreeset collect dup", || { let _p: BTreeSet<K> = (0..4).map(|x| K(0, x.to_string())).collect(); print!("| "); });
    t("btreemap collect dup", || { let _p: BTreeMap<K, D> = (0..4).map(|x| (K(0, x.to_string()), D(x))).collect(); print!("| "); });
    t("hashmap collect dup", || { let _p: HashMap<K, D> = (0..4).map(|x| (K(0, x.to_string()), D(x))).collect(); print!("| "); });
    t("array from vec", || { let _: [D; 3] = v(3).try_into().unwrap(); print!("| "); let _: [D; 2] = v(3).try_into().unwrap(); });
    t("sort by key", || { let mut p = v(4); p.sort_by_cached_key(|x| if x.0 == 2 { panic!() } else { D(20 - x.0) }); });
    t("min_by_key", || { v(4).into_iter().min_by_key(|x| if x.0 == 2 { panic!() } else { D(20 - x.0) }); });
    t("try_fold", || { let _: Option<D> = v(4).into_iter().try_fold(D(50), |a, x| { boom(x, 2); Some(D(a.0 + 1)) }); });
    t("try_for_each", || { let _: Option<()> = v(4).into_iter().try_for_each(|x| { boom(x, 2); Some(()) }); });
    t("into_iter for", || { for x in v(4) { boom(x, 2); } });
    t("eq", || { let _ = v(4).into_iter().map(|x| boom(x, 2)).eq(v(4)); });
    t("cmp", || { let _ = v(4).into_iter().cmp(v(4).into_iter().map(|x| if x.0 == 2 { panic!() } else { x })); });
    t("find_map", || { let _ = v(4).into_iter().find_map(|x| { boom(x, 2); None::<D> }); });
    t("position", || { let _ = v(4).into_iter().position(|x| boom(x, 2).0 == 0); });
    t("nth", || { let _ = v(4).into_iter().map(|x| boom(x, 2)).nth(3); });
    t("repeat_n", || { let _: Vec<D> = std::iter::repeat_n(D(5), 3).enumerate().map(|(i, x)| if i == 1 { panic!() } else { x }).collect(); });
    t("once chain", || { let _: Vec<D> = std::iter::once(D(5)).chain(v(3)).chain([D(8)]).map(|x| boom(x, 0)).collect(); });
}
