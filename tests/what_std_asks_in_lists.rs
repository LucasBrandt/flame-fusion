// Which comparisons iterators, slices, sorts, heaps and trees call, and how often.
use std::cell::RefCell;
use std::cmp::{Ordering, Reverse};
use std::collections::*;
use std::rc::Rc;
thread_local!(static LOG: RefCell<String> = RefCell::new(String::new()));
fn log(s: &str) { LOG.with(|l| { let mut l = l.borrow_mut(); l.push_str(s); l.push(' '); }) }
#[derive(Debug, Clone, Copy)]
struct K(i32);
impl PartialEq for K {
    fn eq(&self, o: &K) -> bool { log("eq"); self.0 == o.0 }
    fn ne(&self, o: &K) -> bool { log("ne"); self.0 != o.0 }
}
impl Eq for K {}
impl PartialOrd for K {
    fn partial_cmp(&self, o: &K) -> Option<Ordering> { log("pcmp"); self.0.partial_cmp(&o.0) }
    fn lt(&self, o: &K) -> bool { log("lt"); self.0 < o.0 }
    fn le(&self, o: &K) -> bool { log("le"); self.0 <= o.0 }
    fn gt(&self, o: &K) -> bool { log("gt"); self.0 > o.0 }
    fn ge(&self, o: &K) -> bool { log("ge"); self.0 >= o.0 }
}
impl Ord for K {
    fn cmp(&self, o: &K) -> Ordering { log("cmp"); self.0.cmp(&o.0) }
    fn max(self, o: K) -> K { log("max"); if self.0 > o.0 { self } else { o } }
    fn min(self, o: K) -> K { log("min"); if self.0 > o.0 { o } else { self } }
    fn clamp(self, a: K, b: K) -> K { log("clamp"); if self.0 < a.0 { a } else if self.0 > b.0 { b } else { self } }
}
#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Debug)]
struct D(K, K);
#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Debug)]
enum E { A(K), B { x: K, y: K }, C }
fn show(what: &str) { let l = LOG.with(|l| std::mem::take(&mut *l.borrow_mut())); println!("{}: {}", what, l); }
macro_rules! t { ($name:expr, $a:expr, $b:expr) => {{
    let (a, b) = ($a, $b);
    let r = a == b; show(&format!("{} == {}", $name, r));
    let r = a != b; show(&format!("{} != {}", $name, r));
}} }
macro_rules! o { ($name:expr, $a:expr, $b:expr) => {{
    let (a, b) = ($a, $b);
    let r = a < b; show(&format!("{} < {}", $name, r));
    let r = a <= b; show(&format!("{} <= {}", $name, r));
    let r = a > b; show(&format!("{} > {}", $name, r));
    let r = a >= b; show(&format!("{} >= {}", $name, r));
    let r = a.partial_cmp(&b); show(&format!("{} partial_cmp {:?}", $name, r));
}} }
macro_rules! c { ($name:expr, $a:expr, $b:expr) => {{
    t!($name, $a, $b); o!($name, $a, $b);
    let (a, b) = ($a, $b);
    let r = a.cmp(&b); show(&format!("{} cmp {:?}", $name, r));
    let r = Ord::max(&a, &b) == &a; show(&format!("{} max {:?}", $name, r));
    let r = Ord::min(&a, &b) == &a; show(&format!("{} min {:?}", $name, r));
}} }
fn v(n: &[i32]) -> Vec<K> { n.iter().map(|i| K(*i)).collect() }
macro_rules! s { ($name:expr, $e:expr) => {{ let r = $e; show(&format!("{} {:?}", $name, r)); }} }
fn main() {
    for (a, b) in [(v(&[1, 2]), v(&[1, 2])), (v(&[1, 2, 3]), v(&[1, 3])), (v(&[2]), v(&[1, 5])), (v(&[1]), v(&[1, 2]))] {
        println!("--- {:?} {:?}", a, b);
        s!("eq", a.iter().eq(b.iter())); s!("ne", a.iter().ne(b.iter()));
        s!("lt", a.iter().lt(b.iter())); s!("le", a.iter().le(b.iter())); s!("gt", a.iter().gt(b.iter())); s!("ge", a.iter().ge(b.iter()));
        s!("cmp", a.iter().cmp(b.iter())); s!("pcmp", a.iter().partial_cmp(b.iter()));
        s!("into eq", a.clone().into_iter().eq(b.clone())); s!("into ne", a.clone().into_iter().ne(b.clone()));
        s!("into lt", a.clone().into_iter().lt(b.clone())); s!("into cmp", a.clone().into_iter().cmp(b.clone()));
        s!("map eq", a.iter().map(|x| Some(*x)).eq(b.iter().map(|x| Some(*x))));
        s!("starts", a.starts_with(&b)); s!("ends", a.ends_with(&b)); s!("contains", a.contains(&b[0])); s!("dcontains", VecDeque::from(a.clone()).contains(&b[0]));
        s!("lcontains", a.iter().copied().collect::<LinkedList<_>>().contains(&b[0]));
        s!("strip", a.strip_prefix(&b[..]).is_some()); s!("strip suffix", a.strip_suffix(&b[..]).is_some());
        s!("array eq", <[K; 2]>::try_from(a.clone()).ok() == <[K; 2]>::try_from(b.clone()).ok());
        s!("array ne", <[K; 2]>::try_from(a.clone()).ok() != <[K; 2]>::try_from(b.clone()).ok());
        s!("assert_eq", std::panic::catch_unwind(|| assert_eq!(a, b)).is_ok()); s!("assert_ne", std::panic::catch_unwind(|| assert_ne!(a, b)).is_ok());
        s!("max", a.iter().max()); s!("min", a.iter().min()); s!("into max", a.clone().into_iter().max()); s!("into min", a.clone().into_iter().min());
        s!("max_by", a.iter().max_by(|x, y| x.partial_cmp(y).unwrap())); s!("max_by_key", a.iter().max_by_key(|x| **x)); s!("min_by_key", a.iter().min_by_key(|x| **x));
        s!("slices", a[..] == b[..]); s!("slices ne", a[..] != b[..]); s!("slices lt", a[..] < b[..]);
        s!("vec of vec", vec![a.clone()] == vec![b.clone()]); s!("vec of vec !=", vec![a.clone()] != vec![b.clone()]); s!("vec of vec <", vec![a.clone()] < vec![b.clone()]);
        s!("option of vec", Some(&a) == Some(&b)); s!("option of vec !=", Some(&a) != Some(&b)); s!("option of vec <", Some(&a) < Some(&b));
        s!("tuple of vec", (1, &a) == (1, &b)); s!("tuple of vec !=", (1, &a) != (1, &b)); s!("tuple of vec <", (1, &a) < (1, &b)); s!("tuple of vec >=", (1, &a) >= (1, &b));
        s!("tuples", (a[0], b[0], 1) < (b[0], a[0], 2)); s!("tuples", (a[0], b[0]) > (b[0], a[0])); s!("max of 2", a[0].max(b[0])); s!("clamp", a[0].clamp(b[0], K(9)));
        s!("cmp::max", std::cmp::max(&a, &b).len()); s!("cmp::min", std::cmp::min(a[0], b[0]));
        s!("is_sorted", a.is_sorted()); s!("is_sorted it", a.iter().is_sorted()); s!("is_sorted_by_key", a.is_sorted_by_key(|x| *x));
        s!("range contains", (a[0]..b[0]).contains(&a[0])); s!("range= contains", (a[0]..=b[0]).contains(&a[0])); s!("range empty", (a[0]..b[0]).is_empty()); s!("range= empty", (a[0]..=b[0]).is_empty());
        s!("then", a[0].cmp(&b[0]).then_with(|| a.cmp(&b))); s!("position", a.iter().position(|x| x == &b[0])); s!("position ne", a.iter().position(|x| x != &b[0]));
        s!("binary", b.binary_search(&a[0])); s!("partition", b.partition_point(|x| x < &a[0]));
        let mut d = [a.clone(), b.clone()].concat(); d.dedup(); s!("dedup", d);
        let mut d = [a.clone(), b.clone()].concat(); d.dedup_by_key(|x| *x); s!("dedup key", d);
        let mut d = [a.clone(), b.clone()].concat(); d.sort(); s!("sort", d);
        let mut d = [a.clone(), b.clone()].concat(); d.sort_by_key(|x| Reverse(*x)); s!("sort_by_key", d);
        let mut d = [a.clone(), b.clone()].concat(); d.sort_unstable(); s!("sort_unstable", d);
        let mut d = [a.clone(), b.clone()].concat(); d.sort_by(|x, y| y.cmp(x)); s!("sort_by", d);
        let mut d = [a.clone(), b.clone()].concat(); d.sort_by_cached_key(|x| *x); s!("cached", d);
        let mut h = BinaryHeap::from(a.clone()); s!("heap", h.len()); h.extend(b.iter().copied()); s!("heap extend", h.len()); s!("heap pop", h.pop()); h.push(b[0]); s!("heap push", h.len()); s!("heap sorted", h.into_sorted_vec());
        let mut m = BTreeMap::new(); for x in a.iter().chain(&b) { m.insert(*x, 1); } s!("btree", m.len()); s!("btree get", m.get(&b[0])); s!("btree range", m.range(a[0]..).count()); s!("btree remove", m.remove(&a[0]));
        let x: BTreeSet<K> = a.iter().copied().collect(); s!("set", x.len()); let y: BTreeSet<K> = b.iter().copied().collect(); s!("set2", y.len());
        s!("set eq", x == y); s!("set ne", x != y); s!("set lt", x < y); s!("subset", x.is_subset(&y)); s!("union", x.union(&y).count()); s!("inter", x.intersection(&y).count()); s!("diff", x.difference(&y).count());
        s!("chunk_by", a.chunk_by(|x, y| x == y).count()); s!("windows", a.windows(2).filter(|w| w[0] < w[1]).count());
        s!("split", a.split(|x| x == &b[0]).count()); s!("cow", std::borrow::Cow::Borrowed(&a[..]) == std::borrow::Cow::Borrowed(&b[..])); s!("cow ne", std::borrow::Cow::Borrowed(&a[..]) != std::borrow::Cow::Borrowed(&b[..]));
        s!("nested derive", D(a[0], b[0]) != D(b[0], b[0])); s!("vec derive", vec![D(a[0], b[0])] == vec![D(b[0], b[0])]); s!("opt derive <", Some(D(a[0], b[0])) < Some(D(b[0], b[0])));
        s!("result", Ok::<_, K>(&a) == Ok(&b)); s!("result !=", Ok::<_, K>(&a) != Ok(&b)); s!("result <", Ok::<_, K>(&a) < Ok(&b));
    }
}
