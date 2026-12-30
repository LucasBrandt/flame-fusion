use std::iter::zip; use std::cell::Cell;
#[derive(Debug, Clone)] struct D(i32); impl Drop for D { fn drop(&mut self) { println!("  drop {}", self.0) } }
macro_rules! t { ($n:literal, $z:expr) => { println!("{} for", $n); for x in $z { println!("{x:?}"); } println!("{} collect", $n); println!("{:?}", $z.collect::<Vec<_>>().len()); println!("{} next", $n); let mut z = $z; while let Some(x) = z.next() { println!("{x:?}"); } println!("{:?}", z.next()); println!("{} nth", $n); let mut z = $z; println!("{:?} {:?} {:?}", z.nth(1), z.size_hint(), z.nth(1)); drop(z); println!("{} back", $n); let mut z = $z; println!("{:?}", z.next_back()); println!("{:?}", z.next()); println!("{:?}", z.next_back()); } }
fn say<T: std::fmt::Debug>(x: T) -> T { println!("  f {x:?}"); x }
fn count(a: Vec<i32>, b: Vec<i32>) -> (i32, i32) { let mut n = 0; let mut s = 0; for (x, y) in a.into_iter().map(|x| { n += 1; x * 2 }).zip(b) { s += x * y; } (n, s) }
fn count2(a: Vec<i32>, b: Vec<i32>) -> (i32, i32) { let n = Cell::new(0); let mut s = 0; let it = a.into_iter().inspect(|_| n.set(n.get() + 1)); for (x, y) in it.zip(b) { s += x * y; } (n.get(), s) }
fn ids(names: &[&str]) -> Vec<(u32, String)> { let mut next = 0; let mut id = || { next += 1; next }; let mut v = vec![]; for (a, b) in std::iter::repeat_with(|| id()).zip(names) { v.push((a, b.to_string())); } v.push((id(), "last".into())); v }
fn main() {
  let v = vec![1, 2, 3, 4]; let s = [7, 8];
  t!("drops", vec![D(1), D(2), D(3)].into_iter().zip(s.iter()));
  t!("drops map", vec![D(1), D(2), D(3)].into_iter().map(say).zip(s.iter()));
  t!("drops map strings", vec!["a".to_string(), "b".into(), "c".into()].into_iter().map(say).zip(s.iter()));
  t!("map, drops", v.iter().map(say).zip(vec![D(5), D(6)]));
  t!("boxes", vec![Box::new(1), Box::new(2), Box::new(3)].into_iter().map(say).zip(s));
  println!("{:?} {:?}", count(vec![1, 2, 3, 4], vec![5, 6]), count2(vec![1, 2, 3, 4], vec![5, 6]));
  println!("{:?}", ids(&["x", "y"])); println!("{:?}", zip(v.iter().map(say), s).map(|(a, b)| a * b).sum::<i32>());
}
