use std::collections::*;
use std::iter;
// capacity & misc after all changes, plus hashing order with fixed hasher and drops
use std::hash::{BuildHasherDefault, Hasher, BuildHasher};
#[derive(Default, Clone)] struct Fx(u64);
impl Hasher for Fx { fn finish(&self) -> u64 { self.0 } fn write(&mut self, b: &[u8]) { for x in b { self.0 = (self.0.rotate_left(5) ^ *x as u64).wrapping_mul(0x517cc1b727220a95) } } fn write_u32(&mut self, n: u32) { self.0 = (self.0.rotate_left(5) ^ n as u64).wrapping_mul(0x517cc1b727220a95) } }
type Map<K, V> = HashMap<K, V, BuildHasherDefault<Fx>>; type Set<K> = HashSet<K, BuildHasherDefault<Fx>>;
struct D(u32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0) } }
fn main() {
    let mut m: Map<u32, D> = (0..20).map(|i| (i * 7, D(i))).collect(); println!("{:?} {}", m.keys().collect::<Vec<_>>(), m.capacity()); m.retain(|k, _| k % 2 == 0); println!(); m.insert(14, D(99)); println!(); for i in 0..5 { m.remove(&(i * 14)); } println!(); println!("{:?}", m.iter().map(|(k, v)| (*k, v.0)).collect::<Vec<_>>()); for (k, v) in m { if k > 100 { break } print!("{k}:{} ", v.0); } println!();
    let a: Set<&str> = "the quick brown fox jumps over the lazy dog".split(' ').collect(); let b: Set<&str> = ["fox", "cat", "dog"].into_iter().collect(); println!("{a:?}\n{:?} {:?} {:?} {:?}", a.intersection(&b).collect::<Vec<_>>(), a.difference(&b).collect::<Vec<_>>(), b.symmetric_difference(&a).collect::<Vec<_>>(), &a | &b); let mut c = a.clone(); c.extend(&b); println!("{:?} {}", c, c.capacity()); println!("{:?}", c.drain().take(3).collect::<Vec<_>>()); println!("{}", BuildHasherDefault::<Fx>::default().hash_one(5u32));
    let mut g: Map<String, Vec<u32>> = Map::default(); for (i, w) in "a b c a b a".split(' ').enumerate() { g.entry(w.into()).or_default().push(i as u32) } let mut e: Vec<_> = g.into_iter().collect(); println!("{e:?}"); e.sort_by_key(|(_, v)| iter::once(v.len()).map(|n| usize::MAX - n).next()); println!("{e:?}");
    let v: Vec<u32> = (0..10).filter(|x| x % 3 == 0).collect(); println!("{} {}", v.len(), v.capacity()); let mut s = String::from("abc"); s.push('d'); println!("{}", s.capacity()); let mut q: VecDeque<u8> = (0..5).collect(); q.rotate_left(2); q.push_front(9); println!("{:?} {}", q.as_slices(), q.capacity()); let w: Vec<u16> = vec![1, 2, 3].into_iter().map(|x: u32| x as u16).collect(); println!("{}", w.capacity());
}
