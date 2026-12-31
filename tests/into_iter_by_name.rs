// `<T as IntoIterator>::into_iter(x)`, with `_` for T as well, and the function as a value: what the items are.
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::mem::size_of_val;
struct Loud(u8);
impl Drop for Loud { fn drop(&mut self) { println!("drop {}", self.0); } }
struct Mine(Vec<u8>);
impl IntoIterator for Mine { type Item = u8; type IntoIter = std::vec::IntoIter<u8>; fn into_iter(self) -> Self::IntoIter { self.0.into_iter() } }
impl<'a> IntoIterator for &'a Mine { type Item = &'a u8; type IntoIter = std::slice::Iter<'a, u8>; fn into_iter(self) -> Self::IntoIter { self.0.iter() } }
fn boxed() -> Box<[u8]> { vec![1u8, 2].into() }
fn sizes<T>(it: impl Iterator<Item = T>) -> Vec<usize> { it.map(|x| size_of_val(&x)).collect() }
fn apply<A, B>(f: impl Fn(A) -> B, a: A) -> B { f(a) }
fn all<I: IntoIterator>(i: I) -> usize { let f = I::into_iter; let g = <I as IntoIterator>::into_iter; let _ = g; f(i).count() }
fn main() {
    println!("{:?}", sizes(<_ as IntoIterator>::into_iter(boxed())));
    println!("{:?}", sizes(<_ as IntoIterator>::into_iter([1u8, 2])));
    println!("{:?}", sizes(<_ as IntoIterator>::into_iter(&[1u8, 2])));
    println!("{:?}", sizes(<_ as IntoIterator>::into_iter(vec![1u16])));
    println!("{:?}", sizes(<Box<[u8]> as IntoIterator>::into_iter(boxed())));
    println!("{:?}", sizes(<Box<[u8]>>::into_iter(boxed())));
    println!("{:?}", sizes(<&Box<[u8]> as IntoIterator>::into_iter(&boxed())));
    println!("{:?}", sizes(<&[u8] as IntoIterator>::into_iter(&boxed())));
    println!("{:?}", sizes(<[u8; 2] as IntoIterator>::into_iter([1, 2])));
    println!("{:?}", sizes(<[u8; 2]>::into_iter([1, 2])));
    println!("{:?}", sizes(<Vec<u32> as IntoIterator>::into_iter(vec![1, 2])));
    println!("{:?}", sizes(<Vec<u32>>::into_iter(vec![1, 2])));
    println!("{:?}", <Option<u8> as IntoIterator>::into_iter(Some(1)).next());
    println!("{:?}", <String as Into<Vec<u8>>>::into("ab".to_string()));
    let f = IntoIterator::into_iter; println!("{:?}", sizes(f(boxed())));
    let f = IntoIterator::into_iter; println!("{:?}", sizes(f([1u8, 2, 3])));
    let f = IntoIterator::into_iter; println!("{:?}", sizes(f(&vec![1u8, 2, 3])));
    let f = <Box<[u8]> as IntoIterator>::into_iter; println!("{:?}", sizes(f(boxed())));
    let f = <Vec<u8> as IntoIterator>::into_iter; println!("{:?}", sizes(f(vec![1])));
    let f = <_ as IntoIterator>::into_iter; println!("{:?}", sizes(f(vec![1u8])));
    let f = Vec::<u8>::into_iter; println!("{:?}", sizes(f(vec![1u8])));
    let f = <Box<[u8]>>::into_iter; println!("{:?}", sizes(f(boxed())));
    println!("{:?}", sizes(apply(IntoIterator::into_iter, boxed())));
    println!("{:?}", sizes(apply(<Box<[u8]> as IntoIterator>::into_iter, boxed())));
    println!("{:?}", sizes(vec![boxed(), boxed()].into_iter().flat_map(IntoIterator::into_iter)));
    println!("{:?}", sizes(vec![boxed(), boxed()].into_iter().flat_map(<Box<[u8]> as IntoIterator>::into_iter)));
    println!("{:?}", sizes([[1u8, 2], [3, 4]].iter().flat_map(<_ as IntoIterator>::into_iter)));
    println!("{:?}", sizes(<_ as IntoIterator>::into_iter(Mine(vec![1]))));
    println!("{:?}", sizes(<Mine as IntoIterator>::into_iter(Mine(vec![1]))));
    println!("{:?}", sizes(<&Mine as IntoIterator>::into_iter(&Mine(vec![1]))));
    println!("{:?}", sizes(<&Mine>::into_iter(&Mine(vec![1]))));
    let f = IntoIterator::into_iter; println!("{:?}", sizes(f(Mine(vec![1]))));
    let f = Mine::into_iter; println!("{:?}", sizes(f(Mine(vec![1]))));
    println!("{} {} {}", all(boxed()), all([1u16, 2, 3]), all(&Mine(vec![1, 2])));
    let l: Box<[Loud]> = vec![Loud(1), Loud(2), Loud(3)].into();
    { let mut i = <Box<[Loud]> as IntoIterator>::into_iter(l); let a = i.next(); println!("one {}", a.unwrap().0); }
    let l: Box<[Loud]> = vec![Loud(4), Loud(5)].into();
    let f = IntoIterator::into_iter; for x in f(l) { println!("got {}", x.0); }
    let mut m: Vec<(u8, u16)> = <HashMap<u8, u16> as IntoIterator>::into_iter(HashMap::from([(1, 2)])).collect(); m.sort();
    println!("{:?} {:?}", m, <_ as IntoIterator>::into_iter(BTreeMap::from([(1u8, 2u8)])).collect::<Vec<_>>());
    println!("{:?} {}", <VecDeque<u8> as IntoIterator>::into_iter(VecDeque::from([1])).next(), <HashSet<u8> as IntoIterator>::into_iter(HashSet::from([1])).count());
    println!("{:?}", <std::ops::Range<u8> as IntoIterator>::into_iter(0..3).rev().collect::<Vec<_>>());
    let i = <Box<[u8]> as IntoIterator>::into_iter(boxed()); println!("{:?} {}", i.as_slice(), i.len());
    let v: Vec<u8> = <_ as FromIterator<_>>::from_iter([1u8]); println!("{:?} {}", v, <_ as Clone>::clone(&5u8));
    let e: Box<dyn Iterator<Item = u8>> = Box::new(0..2); println!("{:?}", <Box<dyn Iterator<Item = u8>> as IntoIterator>::into_iter(e).count());
}
