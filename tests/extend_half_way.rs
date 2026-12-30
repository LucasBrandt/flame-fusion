use std::collections::*;
use std::panic::{catch_unwind, AssertUnwindSafe};
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone)]
struct D(u32);
impl Drop for D { fn drop(&mut self) { print!("d{} ", self.0); } }
fn v(n: u32) -> Vec<D> { (0..n).map(D).collect() }
fn boom(x: D, at: u32) -> D { if x.0 == at { panic!("boom") } D(x.0 + 100) }
fn t<T: std::fmt::Debug>(name: &str, mut c: T, f: impl FnOnce(&mut T)) {
    print!("{name}: ");
    let r = catch_unwind(AssertUnwindSafe(|| f(&mut c)));
    println!("{} {c:?}", if r.is_err() { "caught" } else { "fine" });
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    t("vec", vec![D(80)], |c| c.extend(v(5).into_iter().map(|x| boom(x, 2))));
    t("vec filter", vec![D(80)], |c| c.extend(v(5).into_iter().filter(|_| true).map(|x| boom(x, 2))));
    t("deque", VecDeque::from([D(80)]), |c| c.extend(v(5).into_iter().map(|x| boom(x, 2))));
    t("deque filter", VecDeque::from([D(80)]), |c| c.extend(v(5).into_iter().filter(|_| true).map(|x| boom(x, 2))));
    t("list", LinkedList::from([D(80)]), |c| c.extend(v(5).into_iter().map(|x| boom(x, 2))));
    t("btree", BTreeMap::from([(1, D(80))]), |c| c.extend(v(5).into_iter().map(|x| (x.0, boom(x, 2)))));
    t("btreeset", BTreeSet::from([D(80)]), |c| c.extend(v(5).into_iter().map(|x| boom(x, 2))));
    t("hash", HashMap::from([(1, D(80))]), |c| c.extend(v(5).into_iter().map(|x| (1, boom(x, 2)))));
    t("hashset", HashSet::from([D(100)]), |c| c.extend(v(5).into_iter().map(|x| boom(x, 1))));
    t("heap", BinaryHeap::from([D(80)]), |c| c.extend(v(5).into_iter().map(|x| boom(x, 2))));
    t("string", String::from("a"), |c| c.extend(v(5).into_iter().map(|x| boom(x, 2).0.to_string())));
    t("string char", String::from("a"), |c| c.extend(v(5).into_iter().map(|x| { boom(x, 2); 'c' })));
    t("ints", vec![1], |c| c.extend((0..5).map(|x| if x == 3 { panic!() } else { x })));
    t("ints refs", vec![1], |c| c.extend([1, 2, 3, 4].iter().inspect(|x| if **x == 3 { panic!() })));
    t("strings", vec![String::new()], |c| c.extend((0..5).map(|x| if x == 3 { panic!() } else { x.to_string() })));
    t("splice", v(4), |c| { c.splice(1..3, (0..5).map(|x| if x == 3 { panic!() } else { D(x + 40) })); });
    t("splice drain", v(4), |c| { let _: Vec<D> = c.splice(1..3, v(3).into_iter().map(|x| boom(x, 1))).collect(); });
    t("resize_with", v(2), |c| { let mut n = 10; c.resize_with(6, || { n += 1; if n == 13 { panic!() } D(n) }); });
    t("retain", v(5), |c| c.retain(|x| if x.0 == 3 { panic!() } else { x.0 != 1 }));
    t("dedup", v(5), |c| c.dedup_by(|a, b| if a.0 == 3 { panic!() } else { a.0 == 1 }));
    t("tuple", (vec![D(80)], vec![D(81)]), |c| c.extend(v(5).into_iter().map(|x| (D(50 + x.0), boom(x, 2)))));
    t("extract_if", v(5), |c| { let _: Vec<D> = c.extract_if(.., |x| if x.0 == 3 { panic!() } else { x.0 != 1 }).collect(); });
    t("fill_with", v(4), |c| { let mut n = 10; c.fill_with(|| { n += 1; if n == 13 { panic!() } D(n) }); });
    t("map entry", BTreeMap::from([(1, v(2))]), |c| { c.entry(2).or_insert_with(|| { panic!() }); });
    t("by_ref", (v(5).into_iter(), 0), |c| { let _: Vec<D> = c.0.by_ref().map(|x| boom(x, 2)).collect(); });
    t("heap retain", BinaryHeap::from([D(1)]), |c| c.retain(|_| panic!()));
}
