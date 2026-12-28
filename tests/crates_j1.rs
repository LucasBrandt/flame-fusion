use std::hash::{Hash, Hasher}; use std::collections::HashMap;
struct By<I: Iterator, V, F> { iter: I, used: HashMap<V, ()>, f: F }
impl<I: Iterator, V: Eq + Hash, F: FnMut(&I::Item) -> V> Iterator for By<I, V, F> { type Item = I::Item; fn next(&mut self) -> Option<I::Item> { let Self { iter, used, f } = self; iter.find(|v| used.insert(f(v), ()).is_none()) } fn count(self) -> usize { let mut k = self.f; self.iter.map(move |e| k(&e)).count() } }
struct Un<I: Iterator> { iter: By<I, I::Item, ()> } impl<I: Iterator> Iterator for Un<I> where I::Item: Eq + Hash + Clone { type Item = I::Item; fn next(&mut self) -> Option<I::Item> { let used = &mut self.iter.used; self.iter.iter.find_map(|v| if used.insert(v.clone(), ()).is_none() { Some(v) } else { None }) } }
trait Has<I> { type Comb: From<I> + Iterator; } struct T1<I>(I); impl<I> From<I> for T1<I> { fn from(i: I) -> Self { T1(i) } } impl<I: Iterator> Iterator for T1<I> { type Item = (I::Item,); fn next(&mut self) -> Option<Self::Item> { self.0.next().map(|x| (x,)) } } impl<I: Iterator> Has<I> for (I::Item,) { type Comb = T1<I>; }
fn combos<T, I>(i: I) -> T::Comb where I: Iterator + Clone, T: Has<I> { T::Comb::from(i) }
#[derive(Debug)] struct AV<T> { v: Vec<T> } impl<T: Hash> Hash for AV<T> { fn hash<H: Hasher>(&self, h: &mut H) { self.v.hash(h) } }
mod q { pub fn empty() -> Vec<u8> { vec![] } pub trait Sh { fn sh(&self) -> Vec<u8>; }
 macro_rules! sm { ($t:ty) => { mod shrinker { pub struct S; impl S { pub fn new(x: $t) -> Vec<u8> { if x == 0 { super::empty() } else { vec![x as u8] } } } } }; }
 macro_rules! arb { ($($t:tt),*) => { $(impl Sh for $t { fn sh(&self) -> Vec<u8> { sm!($t); shrinker::S::new(*self) } })* }; } arb!(u16, u32); }
macro_rules! simd { ($(#[cfg($p:meta)])? unsafe impl $n:ident for $m:ident) => { $(#[cfg($p)])? fn $m() -> &'static str { stringify!($n) } }; } simd!(#[cfg(all(unix, not(feature = "zz")))] unsafe impl Zero for yes); simd!(#[cfg(not(unix))] unsafe impl Zero for yes);
fn main() { use q::Sh; println!("{:?}", Un { iter: By { iter: vec![1, 2, 1, 3].into_iter(), used: HashMap::new(), f: () } }.collect::<Vec<_>>()); println!("{:?}", By { iter: vec!["a", "bb", "c"].into_iter(), used: HashMap::new(), f: |s: &&str| s.len() }.collect::<Vec<_>>());
 println!("{:?}", combos::<(i32,), _>(0..2).collect::<Vec<_>>()); println!("{:?}", AV { v: vec![1.5f32] }); println!("{:?} {:?}", 0u16.sh(), 5u32.sh()); println!("{}", yes()); let mut hs = std::collections::hash_map::DefaultHasher::new(); std::thread::current().id().hash(&mut hs); AV { v: vec![1u8] }.hash(&mut hs); }
