use std::hash::{Hash, Hasher}; use std::collections::hash_map::DefaultHasher;
struct Bk<K, V> { h: u64, key: K, value: V } impl<K, V> Bk<K, V> { fn refs(&self) -> (&K, &V) { (&self.key, &self.value) } }
struct Sl<K, V> { e: [Bk<K, V>] } struct It<'a, K, V>(std::slice::Iter<'a, Bk<K, V>>); impl<'a, K, V> Iterator for It<'a, K, V> { type Item = (&'a K, &'a V); fn next(&mut self) -> Option<Self::Item> { self.0.next().map(Bk::refs) } }
impl<K, V> Sl<K, V> { fn from_slice(e: &[Bk<K, V>]) -> &Self { unsafe { &*(e as *const [Bk<K, V>] as *const Self) } } fn len(&self) -> usize { self.e.len() } fn iter(&self) -> It<'_, K, V> { It(self.e.iter()) } }
impl<'a, K, V> IntoIterator for &'a Sl<K, V> { type IntoIter = It<'a, K, V>; type Item = (&'a K, &'a V); fn into_iter(self) -> It<'a, K, V> { self.iter() } }
impl<K: Hash, V: Hash> Hash for Sl<K, V> { fn hash<H: Hasher>(&self, state: &mut H) { self.len().hash(state); for (key, value) in self { key.hash(state); value.hash(state); } } }
fn main() { let v = vec![Bk { h: 1, key: 1, value: "a" }, Bk { h: 2, key: 2, value: "b" }]; let s = Sl::from_slice(&v[..]); println!("{} {}", s.len(), v[0].h + v[1].h); for (k, v) in s { println!("{} {}", k, v); } let f = |s: &Sl<i32, &str>| { let mut h = DefaultHasher::new(); s.hash(&mut h); h.finish() }; println!("{}", f(s) == f(Sl::from_slice(&v))); }
