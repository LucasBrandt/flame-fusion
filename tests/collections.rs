use std::cmp::{Ordering, Reverse};
use std::collections::*;
use std::collections::binary_heap::PeekMut;
#[derive(Debug, Clone, Eq, PartialEq)]
struct Task { pri: u32, name: String }
impl Ord for Task { fn cmp(&self, o: &Self) -> Ordering { self.pri.cmp(&o.pri) } }
impl PartialOrd for Task { fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) } }
fn t(pri: u32, name: &str) -> Task { Task { pri, name: name.to_string() } }
struct Noisy(i32);
impl Drop for Noisy { fn drop(&mut self) { print!("~{} ", self.0); } }
fn gather<C: Default + Extend<i32> + IntoIterator<Item = i32> + Clone>(src: &[i32]) -> (usize, i32) {
    let mut c = C::default(); c.extend(src.iter().copied()); c.extend(vec![100]); (c.clone().into_iter().count(), c.into_iter().sum())
}
fn build<T: FromIterator<(char, usize)>>(s: &str) -> T { s.chars().enumerate().map(|(i, c)| (c, i)).collect() }
fn main() {
    // an order that is not equality
    let mut m = BTreeMap::new(); println!("{:?} {:?}", m.insert(t(1, "a"), 1), m.insert(t(1, "b"), 2)); println!("{:?}", m);
    let s: BTreeSet<Task> = [t(2, "x"), t(1, "y"), t(2, "z")].into(); println!("{:?}", s); let mut s2 = s.clone(); println!("{} {:?} {:?}", s2.insert(t(2, "w")), s2.replace(t(2, "v")).map(|t| t.name), s2.last());
    let mut h: BinaryHeap<i32> = vec![3, 1, 4, 1, 5, 9, 2, 6].into(); println!("{:?}", h.iter().collect::<Vec<_>>()); h.push(7); println!("{:?} {:?}", h.pop(), h.clone().into_vec());
    if let Some(mut p) = h.peek_mut() { *p = 0; } println!("{:?} {:?}", h.peek(), h.as_slice()); if let Some(p) = h.peek_mut() { println!("{}", PeekMut::pop(p)); } println!("{:?}", h.clone().into_sorted_vec());
    h.extend([10, 8, 8]); h.retain(|x| x % 3 != 0); println!("{:?}", h); let mut o = BinaryHeap::from([20, 30]); h.append(&mut o); println!("{:?} {}", h.drain().collect::<Vec<_>>(), o.len());
    let mut q = BinaryHeap::new(); for (p, n) in [(2, "b"), (5, "e"), (1, "a"), (5, "f")] { q.push((Reverse(p), n)); } while let Some((Reverse(p), n)) = q.pop() { print!("{p}{n} "); } println!();
    // btree navigation
    let mut b: BTreeMap<i32, &str> = (0..10).map(|i| (i * 10, "v")).collect(); println!("{:?}", b.range(15..=40).map(|(k, _)| *k).collect::<Vec<_>>()); println!("{:?} {:?}", b.range(..30).next_back(), b.range(95..).next());
    for (k, v) in b.range_mut(20..40) { if *k == 20 { *v = "two"; } } let hi = b.split_off(&50); println!("{:?} {:?}", b, hi.keys().rev().take(2).collect::<Vec<_>>());
    if let Some(mut e) = b.first_entry() { *e.get_mut() = "first"; } println!("{:?} {:?}", b.pop_first(), b.last_key_value()); b.entry(10).and_modify(|v| *v = "ten").or_insert("no"); b.entry(11).or_insert_with(|| "eleven"); println!("{:?}", b);
    let gone: Vec<_> = b.extract_if(.., |k, _| k % 20 == 0).collect(); println!("{:?} {:?}", gone, b); b.retain(|k, v| { *v = "kept"; *k > 10 }); println!("{:?}", b);
    let mut c = BTreeMap::new(); for w in "the cat the dog the end".split(' ') { *c.entry(w).or_insert(0) += 1; } println!("{:?} {:?}", c, c.iter().max_by_key(|(_, n)| **n)); let mut inv: BTreeMap<i32, Vec<&str>> = BTreeMap::new(); for (w, n) in &c { inv.entry(*n).or_default().push(w); } println!("{:?}", inv);
    match c.entry("cat") { btree_map::Entry::Occupied(e) => println!("rm {:?}", e.remove_entry()), btree_map::Entry::Vacant(_) => {} } match c.entry("cow") { btree_map::Entry::Vacant(e) => { println!("new {}", e.key()); *e.insert(5) += 1; } _ => {} } println!("{:?} {:?}", c, c.first_key_value());
    let (x, y): (BTreeSet<i32>, BTreeSet<i32>) = ((1..6).collect(), (4..9).collect()); println!("{:?} {:?} {:?} {:?}", x.intersection(&y).collect::<Vec<_>>(), x.difference(&y).count(), x.union(&y).size_hint(), &x ^ &y); println!("{:?} {} {}", &x - &y, x.is_subset(&y), x.is_disjoint(&(7..8).collect()));
    println!("{:?} {:?}", x.range(2..).next(), x.iter().rev().collect::<Vec<_>>()); println!("{}", x < y);
    // linked list and deque
    let mut l: LinkedList<Vec<i32>> = LinkedList::new(); l.push_back(vec![1]); l.push_front(vec![0]); l.back_mut().unwrap().push(5); for v in l.iter_mut() { v.push(9); } let mut l2 = l.split_off(1); l2.append(&mut l); println!("{:?} {:?} {}", l2, l, l2.contains(&vec![0, 9])); println!("{:?}", l2.into_iter().flatten().rev().collect::<LinkedList<_>>());
    let mut d: VecDeque<i32> = (1..=5).collect(); d.rotate_left(2); d.push_front(0); println!("{:?} {:?} {:?}", d, d.iter().rev().step_by(2).collect::<Vec<_>>(), d.get(1)); if let Some(x) = d.front_mut() { *x = 42; } d[2] += 10; d.swap(0, 5); d.make_contiguous().sort(); println!("{:?} {:?}", d, d.binary_search(&4)); for x in d.range_mut(1..3) { *x = -*x; } println!("{:?} {:?} {:?}", d.drain(1..=2).collect::<Vec<_>>(), d, d.contains(&14)); println!("{:?} {:?}", d.remove(9), d.insert(1, 8)); d.resize(6, 1); d.truncate(5); println!("{:?} {}", d, d == [3, 8, 5, 14, 42].into_iter().chain([1]).take(5).collect::<Vec<_>>());
    // generic over collections
    println!("{:?} {:?} {:?} {:?} {:?}", gather::<Vec<i32>>(&[1, 2, 2]), gather::<HashSet<i32>>(&[1, 2, 2]), gather::<BTreeSet<i32>>(&[1, 2, 2]), gather::<VecDeque<i32>>(&[1, 2, 2]), gather::<BinaryHeap<i32>>(&[1, 2, 2])); println!("{:?} {:?}", build::<BTreeMap<char, usize>>("hello"), build::<Vec<(char, usize)>>("ab")); println!("{:?}", build::<HashMap<char, usize>>("hello").len());
    // drops
    { let mut m = BTreeMap::new(); for i in 0..4 { m.insert(i, Noisy(i)); } print!("a "); m.insert(1, Noisy(11)); print!("b "); let r = m.remove(&2); print!("c "); drop(r); m.retain(|k, _| *k > 0); print!("d "); } println!();
    { let mut m = HashMap::new(); m.insert("a", Noisy(1)); m.insert("a", Noisy(2)); print!("x "); m.entry("a").or_insert(Noisy(3)); print!("y "); if let Some(v) = m.get_mut("a") { *v = Noisy(4); } print!("z "); m.clear(); println!("end"); }
    { let mut d: VecDeque<Noisy> = (0..5).map(Noisy).collect(); d.pop_front(); print!("p "); d.truncate(2); print!("t "); d.rotate_left(1); d.push_back(Noisy(9)); print!("q "); let l: LinkedList<Noisy> = d.into_iter().collect(); println!("{}", l.len()); } println!();
}
