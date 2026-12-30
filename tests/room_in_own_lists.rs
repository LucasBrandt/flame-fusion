use std::collections::*;
use std::hash::Hash;
#[derive(Debug, Clone, PartialEq, Default)] struct My<T>(Vec<T>);
impl<T> FromIterator<T> for My<T> { fn from_iter<I: IntoIterator<Item = T>>(it: I) -> Self { My(it.into_iter().collect()) } }
impl<T> Extend<T> for My<T> { fn extend<I: IntoIterator<Item = T>>(&mut self, it: I) { it.into_iter().for_each(|x| self.0.push(x)); } }
impl<T> IntoIterator for My<T> { type Item = T; type IntoIter = std::vec::IntoIter<T>; fn into_iter(self) -> Self::IntoIter { self.0.into_iter() } }
impl<'a, T> IntoIterator for &'a My<T> { type Item = &'a T; type IntoIter = std::slice::Iter<'a, T>; fn into_iter(self) -> Self::IntoIter { self.0.iter() } }
#[derive(Debug)] struct Graph<K: Eq + Hash>(HashMap<K, BTreeSet<K>>);
impl<K: Eq + Hash + Ord + Copy> FromIterator<(K, K)> for Graph<K> { fn from_iter<I: IntoIterator<Item = (K, K)>>(it: I) -> Self { let mut m: HashMap<K, BTreeSet<K>> = HashMap::new(); for (a, b) in it { m.entry(a).or_default().insert(b); } Graph(m) } }
#[derive(Debug)] struct Words(Vec<String>);
impl<'a> FromIterator<&'a str> for Words { fn from_iter<I: IntoIterator<Item = &'a str>>(it: I) -> Self { Words(it.into_iter().map(str::to_owned).collect()) } }
impl FromIterator<char> for Words { fn from_iter<I: IntoIterator<Item = char>>(it: I) -> Self { Words(it.into_iter().map(|c| c.to_string()).collect()) } }
fn main() { zz::go();
    println!("{:?}", "1 2 3".split(' ').map(|s| s.parse()).collect::<Result<My<i32>, _>>());
    println!("{:?}", "1 b 3".split(' ').map(|s| s.parse()).collect::<Result<My<i32>, _>>());
    let v: My<i64> = [1i32, 2].into_iter().map(|x| x.into()).collect(); println!("{v:?}");
    let v: My<i64> = [1i32, 2].into_iter().map(Into::into).collect(); println!("{v:?}");
    let v: My<Option<u8>> = (0..3u8).map(|x| x.checked_sub(1)).collect(); println!("{v:?}");
    let v: Option<My<u8>> = (0..3u8).map(|x| x.checked_sub(1)).collect(); println!("{v:?}");
    let v: My<Option<My<_>>> = (1..3u8).map(|n| (0..n).map(|x| x.checked_mul(200)).collect()).collect(); println!("{v:?}");
    let v: My<String> = "ab cd".split(' ').map(|w| w.chars().rev().collect()).collect(); println!("{v:?}");
    let v: My<My<char>> = "ab cd".split(' ').map(|w| w.chars().collect()).collect(); println!("{v:?}");
    let v: My<HashMap<_, _>> = (1..3).map(|n| [(n, n * n)].into_iter().collect()).collect(); println!("{v:?}");
    let (a, b): (My<_>, Vec<_>) = (0..6).partition_map(|n| if n % 2 == 0 { (Some(n), None) } else { (None, Some(n)) }); println!("{a:?} {b:?}");
    let (a, b): (My<u8>, My<char>) = [(1, 'x'), (2, 'y')].into_iter().unzip(); println!("{a:?} {b:?}");
    let (a, b): (My<i32>, My<i32>) = (1..5).partition(|x| x % 2 == 0); println!("{a:?} {b:?}");
    let mut m = My::default(); m.extend((0..3).map(|i| (0..i).collect::<My<_>>())); m.extend([My(vec![9u8])]); println!("{m:?}");
    let flat: My<_> = m.into_iter().flatten().collect(); println!("{flat:?}");
    let g: Graph<_> = [(1, 2), (1, 3)].into_iter().collect(); println!("{g:?}");
    let g = "ab".chars().zip("cd".chars()).collect::<Graph<_>>(); println!("{}", g.0.len());
    println!("{:?} {:?}", "x y".split(' ').collect::<Words>(), "xy".chars().collect::<Words>());
    let ws: My<Words> = ["p q", "r"].iter().map(|l| l.split(' ').collect()).collect(); println!("{ws:?}");
    let ws: My<Words> = ["pq", "r"].iter().map(|l| l.chars().collect()).collect(); println!("{ws:?}");
    let r: Result<My<My<i32>>, std::num::ParseIntError> = ["1,2", "3"].iter().map(|l| l.split(',').map(str::parse).collect()).collect(); println!("{r:?}");
    let r: Result<My<My<i32>>, std::num::ParseIntError> = ["1,2", "z"].iter().map(|l| l.split(',').map(str::parse).collect()).collect(); println!("{r:?}");
    let s: My<i32> = v_of([3, 4]); println!("{:?} {}", s, (&s).into_iter().sum::<i32>());
}
fn v_of<C: FromIterator<T>, T>(x: [T; 2]) -> C { x.into_iter().collect() }
trait PartitionMap: Iterator + Sized { fn partition_map<A, B, X: Default + Extend<A>, Y: Default + Extend<B>>(self, mut f: impl FnMut(Self::Item) -> (Option<A>, Option<B>)) -> (X, Y) { let (mut x, mut y) = (X::default(), Y::default()); for i in self { let (a, b) = f(i); x.extend(a); y.extend(b); } (x, y) } }
impl<I: Iterator> PartitionMap for I {}

mod zz { pub fn go() { let mut v: Vec<u8> = Vec::with_capacity(3); v.push(1); assert!(v.capacity() > 0); let d: std::collections::VecDeque<u8> = v.into(); assert!(d.as_slices().0.len() == 1); let s = String::from("a"); assert!(s.capacity() > 0); } }
