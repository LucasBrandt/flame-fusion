use std::collections::*;
use std::fmt::{self, Display};
use std::iter::{self, FromIterator, Product, Sum, Peekable, Rev, Zip, Map, Take};
use std::ops::{Add, Mul, Deref, DerefMut, AddAssign};
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct V2(f64, f64);
impl Add for V2 { type Output = V2; fn add(self, o: V2) -> V2 { V2(self.0 + o.0, self.1 + o.1) } }
impl Mul<f64> for V2 { type Output = V2; fn mul(self, k: f64) -> V2 { V2(self.0 * k, self.1 * k) } }
impl AddAssign for V2 { fn add_assign(&mut self, o: V2) { *self = *self + o } }
impl Sum for V2 { fn sum<I: Iterator<Item = V2>>(it: I) -> V2 { it.fold(V2::default(), |a, b| a + b) } }
impl<'a> Sum<&'a V2> for V2 { fn sum<I: Iterator<Item = &'a V2>>(it: I) -> V2 { it.copied().sum() } }
impl Product for V2 { fn product<I: Iterator<Item = V2>>(it: I) -> V2 { it.fold(V2(1.0, 1.0), |a, b| V2(a.0 * b.0, a.1 * b.1)) } }
struct Pairs<I: Iterator> { it: I, last: Option<I::Item> }
impl<I: Iterator> Iterator for Pairs<I> where I::Item: Clone { type Item = (I::Item, I::Item);
    fn next(&mut self) -> Option<Self::Item> { let a = match self.last.take() { Some(x) => x, None => self.it.next()? }; let b = self.it.next()?; self.last = Some(b.clone()); Some((a, b)) }
    fn size_hint(&self) -> (usize, Option<usize>) { let (l, h) = self.it.size_hint(); (l.saturating_sub(1), h) } }
trait PairExt: Iterator + Sized { fn pairs(self) -> Pairs<Self> { Pairs { it: self, last: None } } fn every(self, n: usize) -> Every<Self> { Every(self, n) } }
impl<I: Iterator> PairExt for I {}
struct Every<I>(I, usize);
impl<I: Iterator> Iterator for Every<I> { type Item = I::Item; fn next(&mut self) -> Option<I::Item> { let r = self.0.next(); for _ in 1..self.1 { self.0.next(); } r } }
impl<I: DoubleEndedIterator + ExactSizeIterator> DoubleEndedIterator for Every<I> { fn next_back(&mut self) -> Option<I::Item> { while self.0.len() % self.1 != 1 % self.1 { self.0.next_back()?; } self.0.next_back() } }
struct Stack<T> { v: Vec<T> }
impl<T> Deref for Stack<T> { type Target = [T]; fn deref(&self) -> &[T] { &self.v } }
impl<T> DerefMut for Stack<T> { fn deref_mut(&mut self) -> &mut [T] { &mut self.v } }
impl<T> FromIterator<T> for Stack<T> { fn from_iter<I: IntoIterator<Item = T>>(i: I) -> Self { Stack { v: Vec::from_iter(i) } } }
impl<T> Stack<T> { fn drain_top(&mut self, n: usize) -> impl Iterator<Item = T> + '_ { let at = self.v.len() - n; self.v.drain(at..).rev() } fn iter2(&self) -> Zip<std::slice::Iter<'_, T>, std::ops::RangeFrom<usize>> { self.v.iter().zip(0..) } }
fn show<T: Display>(it: impl IntoIterator<Item = T>, sep: &str) -> String { let mut s = String::new(); for (i, x) in it.into_iter().enumerate() { if i > 0 { s += sep } s += &x.to_string() } s }
fn dynsum(v: &[&dyn Fn(i32) -> i32], x: i32) -> i32 { v.iter().map(|f| f(x)).sum() }
fn compose(fs: Vec<Box<dyn Fn(i32) -> i32>>) -> impl Fn(i32) -> i32 { move |x| fs.iter().fold(x, |a, f| f(a)) }
fn primes() -> impl Iterator<Item = u32> { let mut seen = vec![]; (2..).filter(move |n| { let p = seen.iter().all(|q| n % q != 0); if p { seen.push(*n) } p }) }
fn fib() -> impl Iterator<Item = u64> { iter::successors(Some((0, 1)), |&(a, b)| Some((b, a + b))).map(|p| p.0) }
fn largest<'a, T: PartialOrd>(v: &'a [T]) -> Option<&'a T> { let mut it = v.iter(); let f = it.next()?; Some(it.fold(f, |a, b| if b > a { b } else { a })) }
fn merge<A: Iterator<Item = i32>, B: Iterator<Item = i32>>(a: A, b: B) -> Vec<i32> { let (mut a, mut b) = (a.peekable(), b.peekable()); let mut o = vec![]; loop { let t = match (a.peek(), b.peek()) { (Some(x), Some(y)) => if x <= y { a.next() } else { b.next() }, (Some(_), None) => a.next(), (None, _) => b.next() }; match t { Some(x) => o.push(x), None => return o } } }
#[derive(Debug)] enum Node { Leaf(i32), Tree(Vec<Node>) }
impl Node { fn each(&mut self, f: &mut dyn FnMut(&mut i32)) { match self { Node::Leaf(x) => f(x), Node::Tree(v) => v.iter_mut().for_each(|n| n.each(f)) } } fn leaves(&self) -> Box<dyn Iterator<Item = i32> + '_> { match self { Node::Leaf(x) => Box::new(iter::once(*x)), Node::Tree(v) => Box::new(v.iter().flat_map(|n| n.leaves())) } } }
struct Table(BTreeMap<String, Vec<(u32, bool)>>);
impl fmt::Display for Table { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { self.0.iter().try_for_each(|(k, v)| writeln!(f, "{k:>3}: {}", v.iter().map(|(a, b)| format!("{a}{}", if *b { "+" } else { "-" })).collect::<Vec<_>>().join(","))) } }
fn main() {
    let v = [V2(1.0, 2.0), V2(3.0, 4.0)]; println!("{:?} {:?} {:?}", v.iter().sum::<V2>(), v.iter().map(|v| *v * 2.0).sum::<V2>(), v.into_iter().product::<V2>());
    println!("{:?} {:?}", (1..5).pairs().collect::<Vec<_>>(), "abc".chars().pairs().size_hint()); println!("{:?} {:?}", (0..10).every(3).collect::<Vec<_>>(), (0..10).every(3).rev().collect::<Vec<_>>()); println!("{:?}", ["a", "b", "c"].iter().pairs().map(|(a, b)| a.to_string() + b).every(2).last());
    let mut s: Stack<i32> = (1..=6).collect(); s[0] = 9; s.sort(); s.reverse(); s.iter_mut().for_each(|x| *x += 1); println!("{:?} {} {:?} {:?}", &s[..], s.len(), s.first(), s.iter2().last()); println!("{:?} {:?}", s.drain_top(2).collect::<Vec<_>>(), s.v); { let mut d = s.drain_top(3); d.next(); } println!("{:?}", s.v); println!("{:?}", s.iter().max());
    println!("{} {} {}", show([1, 2], "-"), show(&["a", "b"], ""), show("xyz".chars().rev(), ",")); println!("{}", dynsum(&[&|x| x + 1, &|x| x * x, &i32::abs], -3)); println!("{}", compose(vec![Box::new(|x| x + 1), Box::new(|x| x * 10)])(2));
    println!("{:?} {:?} {:?}", primes().take(8).collect::<Vec<_>>(), fib().skip(10).step_by(10).take(3).collect::<Vec<_>>(), fib().take_while(|x| *x < 100).filter(|x| x % 2 == 0).sum::<u64>()); println!("{:?} {:?} {:?}", largest(&[1.5, 0.2]), largest(&["b", "c", "a"]), largest::<u8>(&[])); println!("{:?}", merge([1, 4, 6].into_iter(), (2..8).step_by(2)));
    let mut t = Node::Tree(vec![Node::Leaf(1), Node::Tree(vec![Node::Leaf(2), Node::Leaf(3)]), Node::Tree(vec![])]); let mut c = 0; t.each(&mut |x| { *x *= 10; c += *x }); println!("{c} {:?} {t:?}", t.leaves().collect::<Vec<_>>());
    let mut tb = Table(BTreeMap::new()); for (i, w) in "b a c a b a".split(' ').enumerate() { tb.0.entry(w.to_string()).or_default().push((i as u32, i % 2 == 0)) } if let Some(v) = tb.0.get_mut("a") { v.retain(|p| p.1 || p.0 > 1); for (n, b) in v.iter_mut() { *n += 1; *b = !*b } v[0].0 = 99; let l = v.last_mut().unwrap(); l.1 ^= true; } print!("{tb}");
    let mut grid = vec![vec!['.'; 5]; 3]; for (y, row) in grid.iter_mut().enumerate() { for (x, c) in row.iter_mut().enumerate().filter(|(x, _)| (x + y) % 2 == 0) { *c = char::from(b'a' + x as u8) } } grid.swap(0, 2); let (a, b) = grid.split_at_mut(1); a[0][0] = 'Z'; b[0].copy_from_slice(&a[0]); std::mem::swap(&mut a[0][1], &mut b[1][2]); println!("{}", grid.iter().map(|r| r.iter().collect::<String>()).collect::<Vec<_>>().join("/"));
    let mut mm: HashMap<u8, HashMap<char, i64>> = HashMap::new(); for (i, c) in "hello world".char_indices() { *mm.entry((i % 2) as u8).or_default().entry(c).or_insert(100) -= i as i64 } let mut x: Vec<_> = mm.into_iter().flat_map(|(k, m)| m.into_iter().map(move |(c, n)| (k, c, n))).collect(); x.sort_unstable_by(|a, b| b.2.cmp(&a.2).then(a.1.cmp(&b.1))); println!("{x:?}");
    let mut arr = [1, 2, 3, 4, 5]; if let [a, .., e] = &mut arr { std::mem::swap(a, e) } if let [_, m @ .., _] = &mut arr[..] { m.reverse(); m[0] = 0 } let [p, q, ..] = arr; println!("{arr:?} {p} {q}"); let r: &mut i32 = arr.iter_mut().find(|x| **x == 0).unwrap(); *r = 42; let mx = arr.iter_mut().max().unwrap(); *mx += 1; println!("{arr:?} {:?}", arr.iter().rposition(|x| *x == 43));
    let mut q = VecDeque::from([Some(1), None, Some(3)]); for x in q.iter_mut() { match x { Some(n) if *n > 2 => *x = None, Some(n) => *n += 1, None => *x = Some(0) } } q.rotate_left(1); if let Some(Some(x)) = q.front_mut() { *x = 5 } println!("{q:?} {:?}", q.make_contiguous().iter().flatten().count());
    let mut hp = BinaryHeap::new(); for w in ["pear", "fig", "apple"] { hp.push((w.len(), std::cmp::Reverse(w))) } if let Some(mut t) = hp.peek_mut() { t.0 = 1 } println!("{:?}", iter::from_fn(|| hp.pop()).map(|(n, r)| (n, r.0)).collect::<Vec<_>>());
    let z: (Vec<_>, HashSet<_>) = [(1, 'a'), (2, 'a')].into_iter().unzip(); println!("{z:?}"); let mut e: (Vec<i32>, String) = Default::default(); e.extend([(1, 'x'), (2, 'y')]); println!("{e:?}"); let ((a, b), c): ((Vec<_>, Vec<_>), Vec<_>) = (0..3).map(|x| ((x, x * 2), x * 3)).unzip(); println!("{a:?}{b:?}{c:?}");
    let rm: Take<Map<Rev<std::vec::IntoIter<i32>>, fn(i32) -> i32>> = vec![1, 2, 3].into_iter().rev().map((|x| x * x) as fn(i32) -> i32).take(2); println!("{:?}", rm.collect::<Vec<_>>()); let mut pk: Peekable<std::str::SplitWhitespace> = "let x = 1".split_whitespace().peekable(); while let Some(w) = pk.next() { if pk.peek().is_none() { println!("last {w}") } }
}
