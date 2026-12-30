use std::iter::zip; use std::collections::*;
#[derive(Clone, Debug, PartialEq)] struct S(i32);
fn say<T: std::fmt::Debug>(x: T) -> T { println!("  f {x:?}"); x }
macro_rules! t { ($n:literal, $z:expr) => { println!("{} for", $n); for x in $z { println!("{x:?}"); } println!("{} collect", $n); println!("{:?}", $z.collect::<Vec<_>>()); println!("{} next", $n); let mut z = $z; while let Some(x) = z.next() { println!("{x:?}"); } println!("{:?}", z.next()); println!("{} nth", $n); let mut z = $z; println!("{:?} {:?} {:?}", z.nth(1), z.size_hint(), z.nth(1)); } }
macro_rules! b { ($n:literal, $z:expr) => { println!("{} back", $n); let mut z = $z; println!("{:?}", z.next_back()); println!("{:?}", z.next()); println!("{:?}", z.next_back()); println!("{:?}", z.next_back()); println!("{:?}", z.next()); println!("{:?}", $z.rev().collect::<Vec<_>>()); } }
macro_rules! both { ($n:literal, $z:expr) => { t!($n, $z); b!($n, $z); } }
fn main() {
  let v = vec![1u8, 2, 3, 4, 5]; let s = [7, 8]; let d = VecDeque::from([1, 2, 3]);
  both!("vec map, slice", v.clone().into_iter().map(say).zip(s.iter()));
  both!("vec map, vec", v.clone().into_iter().map(say).zip(vec![7, 8]));
  both!("slice map, slice", v.iter().map(say).zip(s.iter()));
  both!("slice map, vec", v.iter().map(say).zip(vec![7, 8]));
  both!("slice map, array", v.iter().map(say).zip([7, 8]));
  both!("array map, array", [1, 2, 3, 4].into_iter().map(say).zip([7, 8]));
  both!("range map, slice", (0..5).map(say).zip(s.iter()));
  both!("range map, range", (0..5).map(say).zip(0..2));
  both!("slice, vec map", s.iter().zip(v.clone().into_iter().map(say)));
  both!("slice, slice map", s.iter().zip(v.iter().map(say)));
  both!("strings map, slice", ["a", "b", "c"].map(String::from).to_vec().into_iter().map(say).zip(s.iter()));
  both!("structs map, slice", [S(1), S(2), S(3)].to_vec().into_iter().map(say).zip(s.iter()));
  both!("slice map, structs", v.iter().map(say).zip(vec![S(1), S(2)]));
  both!("deque map, slice", VecDeque::from([1, 2, 3]).into_iter().map(say).zip(s.iter()));
  both!("deque iter map, slice", d.iter().map(say).zip(s.iter()));
  both!("enumerate", v.iter().map(say).enumerate().zip(s.iter()));
  both!("inspect", v.iter().inspect(|x| println!("  i {x}")).zip(s.iter()));
  both!("rev", v.iter().map(say).rev().zip(s.iter()));
  both!("chunks map", v.chunks(2).map(say).zip(s.iter()));
  both!("windows map", v.windows(2).map(say).zip(s.iter()));
  both!("skip", v.iter().map(say).skip(1).zip(s.iter()));
  both!("take", v.iter().map(say).take(4).zip(s.iter()));
  t!("chain", v.iter().chain(s.iter()).map(say).zip(s.iter()));
  both!("nested", zip(zip(v.iter().map(say), v.clone().into_iter().map(say)), s));
  both!("nested slices", zip(zip(v.iter().map(say), v[1..].iter().map(say)), s.iter()));
  t!("chars", "abcd".chars().map(say).zip(s.iter())); both!("bytes", "abcd".bytes().map(say).zip(s.iter()));
  t!("filter", v.iter().filter(|x| **x > 1).map(say).zip(s.iter()));
  t!("btree", BTreeSet::from([1, 2, 3]).into_iter().map(say).zip(s.iter()));
  both!("option", Some(1).into_iter().map(say).zip(None::<i32>)); both!("once", std::iter::once(1).map(say).zip([1; 0]));
}
