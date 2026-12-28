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
impl Clone for D { fn clone(&self) -> D { println!("  clone {}{}", self.0, self.1); D(self.0, "'") } }
fn say(s: &str) { println!("{s}"); }
fn main() {
    say("option");
    let mut o = Some(D(1, "o"));
    o.insert(D(2, "o"));
    o.get_or_insert(D(3, "o"));
    o.get_or_insert_with(|| D(4, "o"));
    say("zip");
    println!("{:?}", Some(D(1, "z")).zip(None::<D>));
    println!("{:?}", None::<D>.zip(Some(D(1, "z"))));
    say("xor");
    println!("{:?}", Some(D(1, "x")).xor(Some(D(2, "x"))));
    println!("{:?}", Some(D(1, "x")).xor(None));
    say("filter");
    println!("{:?}", Some(D(1, "f")).filter(|d| { println!("look"); d.0 > 1 }));
    println!("{}", Some(D(1, "s")).is_some_and(|d| d.0 == 1));
    println!("{}", Some(D(1, "n")).is_none_or(|d| d.0 == 1));
    println!("{}", Some(D(1, "m")).map_or(D(9, "def"), |d| D(d.0 + 1, "m2")).0);
    println!("{}", None.map_or(D(9, "def"), |d: D| D(d.0 + 1, "m2")).0);
    println!("{:?}", o.take_if(|d| d.0 == 2));
    println!("{:?}", o.replace(D(8, "r")));
    say("result");
    let r: Result<D, D> = Ok(D(1, "ok"));
    println!("{:?}", r.is_ok_and(|d| d.0 == 1));
    let r: Result<D, D> = Err(D(1, "err"));
    println!("{:?}", r.unwrap_or_else(|e| D(e.0 + 1, "w")));
    let r: Result<D, D> = Err(D(1, "err"));
    println!("{:?}", r.map_or(0, |d| d.0));
    let r: Result<D, D> = Ok(D(1, "ok2"));
    println!("{:?}", r.map_or(0, |d| d.0));
    let r: Result<D, D> = Err(D(1, "err3"));
    println!("{:?}", r.or_else(|e| if e.0 == 1 { Ok::<D, D>(D(5, "oe")) } else { Err(e) }));
    let r: Result<i32, D> = Err(D(1, "err4"));
    println!("{:?}", r.unwrap_or_default());
    say("vec");
    let mut v = vec![D(1, "v"); 3];
    let _e = vec![D(1, "e"); 0];
    v.resize(2, D(7, "rs"));
    v.resize(4, D(8, "rs"));
    v.resize(4, D(9, "rs"));
    say("fill");
    v.fill(D(5, "fill"));
    say("retain");
    v[1].0 = 6;
    v[3].0 = 6;
    v.retain(|d| { println!("look {}", d.0); d.0 == 5 });
    v.retain_mut(|d| { d.0 += 1; d.0 == 5 });
    say("dedup");
    v.extend([D(1, "a"), D(1, "b"), D(2, "c"), D(2, "d")]);
    v.dedup_by(|a, b| { println!("{} {}", a.1, b.1); a.0 == b.0 });
    v.dedup();
    v.dedup_by_key(|d| d.0 / 10);
    say("clone_from");
    let w = vec![D(3, "w"), D(4, "w")];
    v.clone_from(&w);
    println!("{v:?}");
    v.extend_from_slice(&w);
    v.extend_from_within(..1);
    v.clear();
    say("maps");
    let mut m: HashMap<D, D> = (0..4).map(|i| (D(1, "k"), D(i, "v"))).collect();
    say("extend");
    m.extend([(D(1, "k'"), D(9, "v'"))]);
    say("retain");
    m.retain(|k, v| { println!("? {}", k.0); v.0 == 9 });
    say("occupied");
    if let hash_map::Entry::Occupied(mut e) = m.entry(D(1, "p")) { println!("{:?}", e.insert(D(10, "i"))); println!("{:?}", e.remove()); }
    say("vacant");
    if let hash_map::Entry::Vacant(e) = m.entry(D(1, "p")) { println!("{:?}", e.key()); }
    say("vacant2");
    if let hash_map::Entry::Vacant(e) = m.entry(D(1, "p")) { e.insert(D(3, "i")); }
    m.entry(D(1, "ie")).insert_entry(D(4, "ie"));
    say("clear");
    m.clear();
    let mut b: BTreeMap<D, D> = (0..6).map(|i| (D(i % 3, "k"), D(i, "v"))).collect();
    say("append");
    let mut c: BTreeMap<D, D> = [(D(1, "C"), D(1, "C")), (D(7, "C"), D(7, "C"))].into();
    b.append(&mut c);
    say("extend");
    b.extend([(D(7, "x"), D(7, "x"))]);
    say("pops");
    b.pop_last();
    b.first_entry().unwrap().remove();
    println!("{:?}", b.remove_entry(&D(1, "p")));
    b.retain(|_, _| false);
    say("sets");
    let mut s: BTreeSet<D> = (0..4).map(|i| D(i % 2, "s")).collect();
    println!("{}", s.remove(&D(1, "p")));
    s.extend([D(0, "e")]);
    println!("{:?}", s.get(&D(0, "p")));
    let mut h: HashSet<D> = (0..4).map(|_| D(1, "h")).collect();
    h.extend([D(1, "e")]);
    println!("{}", h.remove(&D(1, "p")));
    h.retain(|d| d.0 == 5);
    h.clear();
    say("deque");
    let mut q: VecDeque<D> = VecDeque::from([D(1, "q"), D(2, "q"), D(3, "q"), D(4, "q")]);
    q.resize(3, D(9, "q"));
    q.remove(1);
    q.swap_remove_back(0);
    q.truncate(0);
    say("heap");
    let mut h = BinaryHeap::from(vec![D(1, "h"), D(5, "h"), D(3, "h")]);
    h.retain(|d| d.0 != 3);
    for d in h.drain() { println!("{d:?}"); }
    say("end");
}
