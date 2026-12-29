// The same for maps, sets, heaps and iterators.
use std::panic::{catch_unwind as c, AssertUnwindSafe as A}; use std::collections::*; use std::collections::binary_heap::PeekMut;
use std::cell::Cell; use std::mem::{forget, ManuallyDrop};
thread_local! { static N: Cell<u32> = Cell::new(0); }
#[derive(PartialEq, Eq, PartialOrd, Ord, Hash)]
struct D(u32, bool);
impl Drop for D { fn drop(&mut self) { N.set(N.get() + 1); if self.1 && !std::thread::panicking() { panic!("boom {}", self.0); } } }
impl Clone for D { fn clone(&self) -> D { if self.1 { panic!("clone") } D(self.0 + 100, false) } }
fn list(bad: u32, n: u32) -> Vec<D> { (0..n).map(|i| D(i, i == bad)).collect() }
fn t(what: &str, f: impl FnOnce()) { N.set(0); let r = c(A(f)); println!("{} {} {}", what, r.is_err(), N.get()); }
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    t("btree clear", || BTreeMap::from_iter(list(1, 5).into_iter().map(|d| (d.0, d))).clear());
    t("btree drop", || drop(BTreeMap::from_iter(list(1, 5).into_iter().map(|d| (d.0, d)))));
    t("btree keys", || drop(BTreeMap::from_iter(list(1, 5).into_iter().map(|d| (d, 1)))));
    t("btree into_iter", || { let mut i = BTreeMap::from_iter(list(2, 5).into_iter().map(|d| (d.0, d))).into_iter(); i.next(); });
    t("btree retain", || BTreeMap::from_iter(list(2, 5).into_iter().map(|d| (d.0, d))).retain(|k, _| k % 2 == 1));
    t("btreeset", || BTreeSet::from_iter(list(2, 5)).clear());
    t("heap clear", || BinaryHeap::from_iter(list(2, 5)).clear());
    t("heap drop", || drop(BinaryHeap::from_iter(list(2, 5))));
    t("heap retain", || BinaryHeap::from_iter(list(2, 5)).retain(|d| d.0 > 3));
    t("list drop", || drop(LinkedList::from_iter(list(2, 5))));
    t("deque drop", || drop(VecDeque::from(list(2, 5))));
    t("hash all", || { let mut m: HashMap<u32, D> = list(9, 5).into_iter().map(|d| (d.0, d)).collect(); m.clear(); });
    t("extend", || { let mut v = list(9, 2); v.extend((0..4).map(|i| if i == 2 { panic!() } else { D(i, false) })); });
    t("extend slice", || { let mut v = list(9, 2); v.extend_from_slice(&[D(1, false), D(2, true), D(3, false)]); });
    t("clone", || { let v = list(2, 4); let _ = v.clone(); });
    t("collect", || { let _: Vec<D> = (0..4).map(|i| if i == 2 { panic!() } else { D(i, false) }).collect(); });
    t("array from_fn", || { let _: [D; 4] = std::array::from_fn(|i| if i == 2 { panic!() } else { D(i as u32, false) }); });
    t("array map", || { let _ = [D(0, false), D(1, false), D(2, false)].map(|d| if d.0 == 1 { panic!() } else { d }); });
    t("zip", || { let _ = list(1, 4).into_iter().zip(list(9, 4)); });
    t("chain", || { let _ = list(1, 4).into_iter().chain(list(9, 4)); });
    t("map", || { let k = D(8, false); let _ = list(1, 4).into_iter().map(move |d| (d.0, k.0)); });
    t("peekable", || { let mut p = list(1, 4).into_iter().peekable(); p.peek(); p.next(); });
    t("fields", || { struct F { a: D, v: Vec<D>, b: D } let _f = F { a: D(0, true), v: list(9, 3), b: D(1, false) }; });
    t("nested", || { let _ = vec![list(1, 3), list(9, 3)]; });
    t("manually", || { let mut v = list(9, 5); let _ = ManuallyDrop::new(v.drain(1..2)); println!("len {}", v.len()); });
    t("deque forget", || { let mut v = VecDeque::from(list(9, 5)); forget(v.drain(1..2)); println!("len {}", v.len()); });
    t("retain_back", || { let mut v = VecDeque::from(list(1, 6)); v.push_front(D(9, false)); v.retain_back(2); println!("{:?}", v.iter().map(|d| d.0).collect::<Vec<_>>()); });
    t("extract_if", || { let mut v = list(2, 6); let _ = v.extract_if(.., |d| d.0 % 2 == 0).count(); });
    let mut h = BinaryHeap::from([2, -1, 5, 4]); let mut p = h.peek_mut().unwrap(); *p = 1; forget(p); println!("{:?}", h.len());
    let mut h = BinaryHeap::from([2, 7, 5, 4]); let mut p = h.peek_mut().unwrap(); *p = 1; println!("{:?}", PeekMut::pop(p)); println!("{:?}", h.into_sorted_vec());
    let mut v = vec![1, 2, 3, 4, 5]; forget(v.splice(2..4, [10, 11, 12])); println!("{:?}", v); forget(v.drain(..1)); println!("{:?}", v);
}
