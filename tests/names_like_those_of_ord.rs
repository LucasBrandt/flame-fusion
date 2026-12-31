// A type with methods of its own called like those of Ord, Hasher, Extend and others, which std never calls.
use std::hash::*; use std::ops::*; use std::collections::*;
#[derive(Clone, Debug, PartialEq, Eq)] struct N(i32);
impl N { fn min(&self, _: N) -> &'static str { "own min" } fn partial_cmp(&self, _: &N) -> i32 { 77 } fn cmp(&self, _: &N) -> i32 { 78 } fn lt(&self, _: &N) -> i32 { 79 } }
impl PartialOrd for N { fn partial_cmp(&self, o: &N) -> Option<std::cmp::Ordering> { Some(Ord::cmp(self, o)) } }
impl Ord for N { fn cmp(&self, o: &N) -> std::cmp::Ordering { o.0.cmp(&self.0) } fn min(self, o: N) -> N { print!("Ord::min "); if self.0 > o.0 { self } else { o } } }
#[derive(Default, Clone)] struct H(u64); impl Hasher for H { fn finish(&self) -> u64 { self.0 } fn write(&mut self, b: &[u8]) { for x in b { self.0 = self.0.wrapping_mul(31) + *x as u64 } } }
impl H { fn finish(&self) -> &'static str { "own finish" } }
#[derive(Default, Clone)] struct B; impl BuildHasher for B { type Hasher = H; fn build_hasher(&self) -> H { H(7) } } impl B { fn build_hasher(&self) -> u8 { 1 } }
struct Bag(Vec<i32>); impl Extend<i32> for Bag { fn extend<I: IntoIterator<Item = i32>>(&mut self, i: I) { for x in i { self.0.push(x) } } } impl Bag { fn extend(&mut self, _: Vec<i32>) { self.0.push(-1) } fn len(&self) -> usize { 0 } }
struct R(i32, i32); impl RangeBounds<i32> for R { fn start_bound(&self) -> Bound<&i32> { Bound::Included(&self.0) } fn end_bound(&self) -> Bound<&i32> { Bound::Excluded(&self.1) } } impl R { fn start_bound(&self) -> i32 { 0 } fn contains(&self, _: &i32) -> &'static str { "own contains" } }
fn main() {
    println!("{:?} {} {}", N(1).min(N(2)), N(1).lt(&N(2)), N(1).cmp(&N(2)));
    println!("{:?} {} {}", std::cmp::min(N(1), N(2)), N(1) < N(2), N(1) >= N(2));
    let mut v = vec![N(1), N(3), N(2)]; v.sort(); println!("{:?} {:?} {:?}", v, v.iter().min(), v.iter().cloned().min());
    let t: BTreeSet<N> = v.into_iter().collect(); println!("{:?}", t);
    println!("{} {}", B.hash_one(5u8), Hasher::finish(&H(3))); println!("{} {}", H(3).finish(), B.build_hasher());
    let mut m: HashMap<u8, u8, B> = HashMap::default(); m.insert(1, 2); println!("{:?}", m);
    let mut b = Bag(vec![]); b.extend(vec![1]); Extend::extend(&mut b, vec![5, 6]); let (mut c, d): (Vec<i32>, Vec<i32>) = (1..5).partition(|x| x % 2 == 0); c.extend(d); println!("{:?} {:?} {}", b.0, c, b.len());
    let s: BTreeMap<i32, char> = [(1, 'a'), (2, 'b'), (3, 'c')].into(); println!("{:?} {} {}", s.range(R(2, 3)).collect::<Vec<_>>(), R(1, 2).start_bound(), R(1, 2).contains(&1));
}
