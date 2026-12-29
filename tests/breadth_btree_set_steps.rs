// Which keys the set operations compare, and when.
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::BTreeSet;
thread_local! { static LOG: RefCell<String> = RefCell::new(String::new()); }
#[derive(PartialEq, Eq, Debug, Clone)]
struct K(i32);
impl PartialOrd for K { fn partial_cmp(&self, o: &K) -> Option<Ordering> { Some(self.cmp(o)) } }
impl Ord for K {
    fn cmp(&self, o: &K) -> Ordering {
        LOG.with(|l| l.borrow_mut().push_str(&format!("{}-{} ", self.0, o.0)));
        self.0.cmp(&o.0)
    }
}
fn told(what: &str) { println!("{what}: {}", LOG.with(|l| std::mem::take(&mut *l.borrow_mut()))); }
fn set(r: impl Iterator<Item = i32>) -> BTreeSet<K> { r.map(K).collect() }
fn main() {
    let pairs = [
        (set(0..5), set(3..8)), (set(0..3), set(5..8)), (set(0..4), set(3..8)), (set(3..8), set(0..4)), (set([2, 30].into_iter()), set(0..40)),
        (set(0..40), set([2, 30, 50].into_iter())), (set(1..4), set(0..6)), (set(0..0), set(1..3)), (set(1..3), set(0..0)), (set(1..2), set(1..2)), (set([1, 4, 9].into_iter()), set(1..10)),
    ];
    told("made");
    for (a, b) in &pairs {
        println!("{:?}", a.union(b).map(|k| k.0).collect::<Vec<_>>());
        told("union");
        println!("{:?} {:?}", a.intersection(b).size_hint(), a.intersection(b).map(|k| k.0).collect::<Vec<_>>());
        told("intersection");
        println!("{:?} {:?}", a.difference(b).size_hint(), a.difference(b).map(|k| k.0).collect::<Vec<_>>());
        told("difference");
        let mut s = a.symmetric_difference(b);
        println!("{:?} {:?}", s.next(), s.size_hint());
        told("symmetric, one");
        println!("{:?}", s.clone().map(|k| k.0).collect::<Vec<_>>());
        told("symmetric");
        println!("{} {} {}", a.is_subset(b), b.is_superset(a), a.is_disjoint(b));
        told("asked");
    }
}
