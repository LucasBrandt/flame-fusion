use std::collections::*;
use std::hash::{Hash, Hasher};
#[derive(Debug)]
struct D(i32, &'static str);
impl Drop for D { fn drop(&mut self) { println!("  drop {}{}", self.0, self.1); } }
impl PartialEq for D { fn eq(&self, o: &D) -> bool { self.0 == o.0 } }
impl Eq for D {}
impl PartialOrd for D { fn partial_cmp(&self, o: &D) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } }
impl Ord for D { fn cmp(&self, o: &D) -> std::cmp::Ordering { self.0.cmp(&o.0) } }
impl Hash for D { fn hash<H: Hasher>(&self, h: &mut H) { self.0.hash(h) } }
fn say(s: &str) { println!("{s}"); }
fn main() {
    say("hashset");
    let mut s = HashSet::new();
    s.insert(D(1, "a"));
    println!("{}", s.insert(D(1, "b")));
    println!("{:?}", s.replace(D(1, "c")));
    say("taken");
    let t = s.take(&D(1, "probe"));
    println!("{t:?}");
    drop(t);
    say("btreeset");
    let mut s = BTreeSet::new();
    s.insert(D(2, "a"));
    s.insert(D(1, "a"));
    println!("{}", s.insert(D(1, "b")));
    println!("{:?}", s.replace(D(2, "c")));
    s.retain(|d| d.0 != 1);
    say("end of btreeset");
    drop(s);
    say("hashmap");
    let mut m = HashMap::new();
    m.insert(D(1, "k"), D(10, "v"));
    m.insert(D(1, "k2"), D(11, "v2"));
    say("entry");
    m.entry(D(1, "k3")).or_insert(D(12, "v3"));
    m.entry(D(1, "k4")).or_insert_with(|| D(13, "v4"));
    *m.entry(D(1, "k5")).or_insert(D(12, "v3")) = D(14, "v5");
    m.entry(D(1, "k6")).and_modify(|v| *v = D(15, "v6"));
    say("remove");
    m.remove(&D(1, "p"));
    say("btreemap");
    let mut m = BTreeMap::new();
    for i in 0..4 { m.insert(D(i, "k"), D(10 + i, "v")); }
    m.insert(D(1, "k2"), D(21, "w"));
    say("pop_first");
    m.pop_first();
    say("split_off");
    let r = m.split_off(&D(2, "q"));
    drop(m);
    say("into_keys");
    for k in r.into_keys() { println!("{k:?}"); break; }
    say("values");
    let m: BTreeMap<i32, D> = (0..3).map(|i| (i % 2, D(i, "x"))).collect();
    say("collected");
    let v: Vec<D> = m.into_values().collect();
    say("vec");
    drop(v);
    say("deque");
    let mut q: VecDeque<D> = (0..5).map(|i| D(i, "q")).collect();
    q.truncate(4);
    q.rotate_left(1);
    q.drain(1..2);
    say("after drain");
    q.pop_front();
    q[0] = D(9, "new");
    q.extend([D(7, "e")]);
    q.retain(|d| d.0 != 7);
    say("heap");
    let mut h: BinaryHeap<D> = vec![D(3, "h"), D(1, "h"), D(2, "h")].into();
    h.pop();
    { let mut t = h.peek_mut().unwrap(); *t = D(0, "z"); }
    say("sorted");
    let v = h.into_sorted_vec();
    println!("{v:?}");
    say("list");
    let mut l = LinkedList::from([D(1, "l"), D(2, "l"), D(3, "l")]);
    l.pop_back();
    let mut o = LinkedList::new();
    o.push_back(D(5, "o"));
    l.append(&mut o);
    let _t = l.split_off(1);
    l.clear();
    say("vec ops");
    let mut v: Vec<D> = (0..8).map(|i| D(i, "v")).collect();
    v.dedup_by_key(|d| d.0 / 2);
    v.swap_remove(0);
    v.splice(0..1, [D(100, "s"), D(101, "s")]);
    say("spliced");
    v.insert(1, D(50, "i"));
    v.truncate(3);
    v.resize_with(4, || D(77, "r"));
    v.fill_with(|| D(1, "f"));
    say("ex");
    let e: Vec<D> = v.extract_if(.., |d| d.0 == 1).take(2).collect();
    say("e");
    drop(e);
    let a = [D(1, "arr"), D(2, "arr")];
    let [x, _] = a;
    say("x");
    drop(x);
    let b: Box<[D]> = vec![D(1, "box")].into_boxed_slice();
    let c: Result<Vec<D>, i32> = (0..3).map(|i| if i == 2 { Err(i) } else { Ok(D(i, "res")) }).collect();
    println!("{c:?}");
    let o: Option<Vec<D>> = vec![Some(D(1, "opt")), None, Some(D(2, "opt"))].into_iter().collect();
    println!("{o:?} {b:?}");
    say("end");
}
