use std::collections::*;
use std::rc::{Rc, Weak};
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct D(i32);
impl Drop for D { fn drop(&mut self) { println!("  drop {}", self.0); } }
fn n(r: &Rc<D>) -> usize { Rc::strong_count(r) }
fn main() {
    let (a, b) = (D(1), D(2));
    let mut m: HashMap<&D, D> = HashMap::new();
    m.insert(&a, D(10));
    m.insert(&a, D(11));
    m.entry(&a).or_insert(D(12));
    m.remove(&a);
    m.insert(&b, D(13));
    m.retain(|_, _| false);
    let mut m: BTreeMap<D, &D> = [(D(5), &a), (D(5), &b)].into();
    m.insert(D(5), &a);
    m.entry(D(5)).or_insert(&b);
    for v in m.into_values() { println!("{v:?}"); }
    let mut v: Vec<(&D, D)> = vec![(&a, D(20)), (&b, D(21)), (&a, D(22))];
    v.truncate(2);
    v.retain(|p| p.1.0 == 21);
    let p = Some((&a, D(30))).unwrap_or((&b, D(31)));
    println!("{p:?}");
    let q: Result<&D, D> = Err(D(40));
    println!("{:?}", q.ok());
    let q: Result<&D, D> = Ok(&a);
    println!("{:?}", q.unwrap_or(&b));
    println!("{:?} {:?}", true.then_some(D(50)), false.then_some(D(51)));
    println!("{:?} {:?}", true.then_some(&a), false.then_some(&b));
    println!("rc");
    let r = Rc::new(D(100));
    let mut v = vec![r.clone(); 5];
    println!("{}", n(&r));
    v.truncate(3); println!("{}", n(&r));
    v.dedup(); println!("{}", n(&r));
    v.resize(4, r.clone()); println!("{}", n(&r));
    v.resize(4, r.clone()); println!("{}", n(&r));
    let mut s: HashSet<Rc<D>> = v.iter().cloned().collect(); println!("{} {}", n(&r), s.len());
    s.insert(r.clone()); println!("{}", n(&r));
    s.remove(&r); println!("{}", n(&r));
    let mut m = HashMap::new();
    for (i, x) in v.drain(..).enumerate() { m.insert(i % 2, x); }
    println!("{}", n(&r));
    m.entry(0).or_insert(r.clone()); println!("{}", n(&r));
    m.entry(0).and_modify(|x| *x = r.clone()); println!("{}", n(&r));
    if let Some(x) = m.get_mut(&1) { *x = Rc::new(D(101)); } println!("{}", n(&r));
    m.clear(); println!("{}", n(&r));
    let cells = vec![std::cell::Cell::new(1); 3]; cells[0].set(5); println!("{cells:?}");
    let mut o = Some(r.clone()); o.get_or_insert(r.clone()); o.insert(r.clone()); println!("{}", n(&r));
    o.take(); println!("{}", n(&r));
    let mut it = vec![r.clone(), r.clone(), r.clone()].into_iter(); it.next(); println!("{}", n(&r)); drop(it); println!("{}", n(&r));
    let mut arr = [Some(r.clone()), None, Some(r.clone())]; arr[0] = None; arr.fill(None); println!("{}", n(&r));
    let w: Vec<Weak<D>> = (0..3).map(|_| Rc::downgrade(&r)).collect(); println!("{} {}", Rc::weak_count(&r), w[0].upgrade().is_some());
    drop(w); println!("{}", Rc::weak_count(&r));
    let mut q: VecDeque<Rc<D>> = VecDeque::new();
    for _ in 0..5 { q.push_back(r.clone()); if q.len() > 2 { q.pop_front(); } } println!("{}", n(&r));
    let (x, y): (Vec<_>, Vec<_>) = q.into_iter().partition(|_| false); println!("{} {} {}", n(&r), x.len(), y.len());
    let g: Vec<Vec<Rc<D>>> = vec![y.clone(), y]; let f: Vec<Rc<D>> = g.into_iter().flatten().skip(1).step_by(2).collect(); println!("{} {}", n(&r), f.len());
    let z = f.into_iter().fold(None, |_, x| Some(x)); println!("{} {}", n(&r), z.is_some());
    println!("end");
}
