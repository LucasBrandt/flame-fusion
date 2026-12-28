use std::collections::*;
use std::fmt::Debug;
use std::iter::{FromIterator, FusedIterator, Peekable};
#[derive(Debug, Default)]
struct Bag { items: Vec<i32>, calls: usize }
impl Extend<i32> for Bag {
    fn extend<I: IntoIterator<Item = i32>>(&mut self, it: I) { self.calls += 1; for x in it { self.items.push(x) } }
}
impl<'a> Extend<&'a i32> for Bag {
    fn extend<I: IntoIterator<Item = &'a i32>>(&mut self, it: I) { self.extend(it.into_iter().copied()) }
}
impl FromIterator<i32> for Bag {
    fn from_iter<I: IntoIterator<Item = i32>>(it: I) -> Self { let mut b = Bag::default(); b.extend(it); b }
}
impl IntoIterator for Bag { type Item = i32; type IntoIter = std::vec::IntoIter<i32>; fn into_iter(self) -> Self::IntoIter { self.items.into_iter() } }
impl<'a> IntoIterator for &'a Bag { type Item = &'a i32; type IntoIter = std::slice::Iter<'a, i32>; fn into_iter(self) -> Self::IntoIter { self.items.iter() } }
impl<'a> IntoIterator for &'a mut Bag { type Item = &'a mut i32; type IntoIter = std::slice::IterMut<'a, i32>; fn into_iter(self) -> Self::IntoIter { self.items.iter_mut() } }

fn gather<T, C: FromIterator<T> + Extend<T> + Debug, I: IntoIterator<Item = T>>(a: I, b: I) -> C { let mut c: C = a.into_iter().collect(); c.extend(b); c }
fn boxed<'a>(n: i32) -> Box<dyn Iterator<Item = i32> + 'a> {
    match n { 0 => Box::new(std::iter::empty()), 1 => Box::new(0..4), 2 => Box::new((0..).step_by(3).take(3)), _ => Box::new(boxed(n - 1).chain(boxed(n - 2)).map(move |x| x * n)) }
}
fn both(it: &mut dyn DoubleEndedIterator<Item = char>) -> (Option<char>, Option<char>) { (it.next(), it.next_back()) }
fn sum(it: &mut dyn Iterator<Item = i32>) -> i32 { let mut s = 0; while let Some(x) = it.next() { s += x; if s > 5 { break } } s }
struct Count { n: u32, log: Vec<String> }
impl Iterator for Count {
    type Item = u32;
    fn next(&mut self) -> Option<u32> { self.log.push("next".into()); if self.n == 0 { None } else { self.n -= 1; Some(self.n) } }
    fn nth(&mut self, k: usize) -> Option<u32> { self.log.push(format!("nth {k}")); self.n = self.n.saturating_sub(k as u32); self.next() }
    fn size_hint(&self) -> (usize, Option<usize>) { (self.n as usize, Some(self.n as usize)) }
}
impl ExactSizeIterator for Count {}
impl FusedIterator for Count {}
impl DoubleEndedIterator for Count { fn next_back(&mut self) -> Option<u32> { self.log.push("back".into()); self.next() } }
fn groups<I: Iterator<Item = char>>(it: &mut Peekable<I>) -> Vec<String> {
    let mut out = vec![];
    while let Some(&c) = it.peek() { let mut s = String::new(); while let Some(d) = it.next_if(|d| d.is_alphabetic() == c.is_alphabetic()) { s.push(d) } out.push(s) }
    out
}
trait Shape { fn area(&self) -> f64; }
struct Sq(f64); struct Ci(f64);
impl Shape for Sq { fn area(&self) -> f64 { self.0 * self.0 } }
impl Shape for Ci { fn area(&self) -> f64 { self.0 * 3.0 } }
fn main() {
    let mut b: Bag = (1..4).collect();
    b.extend(&[7, 8]);
    b.extend(vec![9]);
    for x in &mut b { *x += 1 }
    println!("{b:?} {}", (&b).into_iter().sum::<i32>());
    let v: Vec<i32> = b.into_iter().rev().collect();
    println!("{v:?}");
    let c: Vec<i32> = gather([1, 2], [3, 4]);
    let d: BTreeSet<i32> = gather([4, 2], [3, 4]);
    let e: VecDeque<i32> = gather([1], [2]);
    let f: BTreeMap<i32, char> = gather([(1, 'a')], [(2, 'b')]);
    let g: String = gather(['a'], ['b']);
    let h: LinkedList<i32> = gather([1], [2]);
    let k: BinaryHeap<i32> = gather([1], [2]);
    let l: Bag = gather([1], [2]);
    println!("{c:?} {d:?} {e:?} {f:?} {g:?} {h:?} {k:?} {l:?}");
    for n in 0..6 { println!("{:?} {:?}", boxed(n).collect::<Vec<_>>(), boxed(n).size_hint()); }
    println!("{:?} {:?}", both(&mut "héy".chars()), both(&mut ['a'].into_iter()));
    let mut it = boxed(3); println!("{} {:?}", sum(&mut it), it.collect::<Vec<_>>());
    let mut c = Count { n: 10, log: vec![] };
    println!("{:?} {:?} {:?}", c.by_ref().skip(2).step_by(3).collect::<Vec<_>>(), c.len(), c.next_back());
    println!("{:?}", c.log);
    let mut c = Count { n: 6, log: vec![] };
    let r: Vec<_> = c.by_ref().zip("abc".chars()).collect();
    println!("{r:?} {:?} {:?}", c.log, c.n);
    let mut c = Count { n: 6, log: vec![] };
    println!("{:?} {:?} {:?}", c.by_ref().rev().take(2).collect::<Vec<_>>(), c.by_ref().last(), c.by_ref().max());
    println!("{:?}", c.log.len());
    println!("{:?}", groups(&mut "ab12c3".chars().peekable()));
    let shapes: Vec<Box<dyn Shape>> = vec![Box::new(Sq(2.0)), Box::new(Ci(1.0))];
    println!("{} {:?}", shapes.iter().map(|s| s.area()).sum::<f64>(), shapes.iter().map(|s| s.area()).max_by(|a, b| a.total_cmp(b)));
    let mut its: Vec<Box<dyn Iterator<Item = i32>>> = vec![boxed(1), boxed(2)];
    let mut out = vec![];
    while !its.is_empty() { its.retain_mut(|i| match i.next() { Some(x) => { out.push(x); true } None => false }) }
    println!("{out:?}");
    let mut arr = [[0u8; 3]; 2];
    for (i, row) in arr.iter_mut().enumerate() { for (j, c) in row.iter_mut().enumerate() { *c = (i * 3 + j) as u8 } }
    println!("{arr:?} {:?}", arr.concat());
    let mut opts = vec![Some(1), None, Some(3)];
    for o in opts.iter_mut().flatten() { *o *= 2 }
    for o in &mut opts { if let Some(x) = o { *x += 1 } else { *o = Some(0) } }
    println!("{opts:?}");
    let mut m: HashMap<&str, Vec<i32>> = HashMap::new();
    for (k, v) in [("a", 1), ("b", 2), ("a", 3)] { m.entry(k).or_default().push(v) }
    for v in m.values_mut() { v.iter_mut().for_each(|x| *x = -*x); }
    let mut s: Vec<_> = m.iter().collect(); s.sort();
    println!("{s:?}");
    let mut n: BTreeMap<i32, i32> = (0..5).map(|i| (i, i)).collect();
    for (_, v) in n.range_mut(1..=3) { *v *= 10 }
    if let Some(mut e) = n.first_entry() { *e.get_mut() = 5; }
    if let Some(v) = n.get_mut(&4) { *v += 1 }
    println!("{n:?} {:?}", n.range(..3).next_back());
    let words = "the cat the dog"; let mut f = BTreeMap::<&str, usize>::new();
    for w in words.split(' ') { *f.entry(w).or_insert(0) += 1 }
    println!("{f:?}");
}
