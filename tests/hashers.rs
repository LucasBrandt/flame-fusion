use std::collections::hash_map::{DefaultHasher, Entry, RandomState};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::hash::{BuildHasher, BuildHasherDefault, Hash, Hasher};
#[derive(Default, Clone)]
struct Fnv(u64);
impl Hasher for Fnv {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, bytes: &[u8]) { for b in bytes { self.0 = (self.0 ^ *b as u64).wrapping_mul(0x100000001b3).wrapping_add(7); } }
}
#[derive(Default)]
struct Fx { h: u64 }
impl Fx { fn add(&mut self, x: u64) { self.h = (self.h.rotate_left(5) ^ x).wrapping_mul(0x517cc1b727220a95); } }
impl Hasher for Fx {
    fn write(&mut self, bytes: &[u8]) { for c in bytes.chunks(8) { let mut a = [0u8; 8]; a[..c.len()].copy_from_slice(c); self.add(u64::from_le_bytes(a)); } }
    fn write_u32(&mut self, i: u32) { self.add(i as u64); }
    fn write_usize(&mut self, i: usize) { self.add(i as u64); }
    fn write_u64(&mut self, i: u64) { self.add(i); }
    fn finish(&self) -> u64 { self.h }
}
type FxMap<K, V> = HashMap<K, V, BuildHasherDefault<Fx>>;
type FnvSet<T> = HashSet<T, BuildHasherDefault<Fnv>>;
#[derive(Default)]
struct Trace(Vec<String>);
impl Hasher for Trace {
    fn finish(&self) -> u64 { println!("  [{}]", self.0.join(" ")); 0 }
    fn write(&mut self, b: &[u8]) { self.0.push(format!("{b:?}")); }
    fn write_u8(&mut self, i: u8) { self.0.push(format!("u8 {i}")); }
    fn write_i32(&mut self, i: i32) { self.0.push(format!("i32 {i}")); }
    fn write_isize(&mut self, i: isize) { self.0.push(format!("isize {i}")); }
    fn write_usize(&mut self, i: usize) { self.0.push(format!("usize {i}")); }
}
struct Seeded { seed: u64 }
impl BuildHasher for Seeded { type Hasher = Fnv; fn build_hasher(&self) -> Fnv { Fnv(self.seed) } }
#[derive(Hash, PartialEq, Eq, Debug, Clone, Copy, PartialOrd, Ord)]
enum Shape { Dot, Circle(i32), Rect { w: i32, h: u8 } }
#[derive(Hash, PartialEq, Eq, Debug, Clone)]
struct Key { a: i32, b: String, c: Option<char>, d: (u8, bool), e: Vec<i32>, f: [u16; 2], s: Shape }
struct CaseLess(String);
impl Hash for CaseLess { fn hash<H: Hasher>(&self, h: &mut H) { for b in self.0.bytes() { h.write_u8(b.to_ascii_lowercase()); } h.write_u8(0xff); } }
impl PartialEq for CaseLess { fn eq(&self, o: &Self) -> bool { self.0.eq_ignore_ascii_case(&o.0) } }
impl Eq for CaseLess {}
fn std_hash<T: Hash>(x: &T) -> u64 { let mut h = DefaultHasher::new(); x.hash(&mut h); h.finish() }
fn count<S: BuildHasher + Default>(text: &str) -> Vec<(char, usize)> { let mut m: HashMap<char, usize, S> = HashMap::default(); for c in text.chars() { *m.entry(c).or_default() += 1; } let mut v: Vec<_> = m.into_iter().collect(); v.sort(); v }
fn main() {
    let key = Key { a: -1, b: "hé".into(), c: Some('x'), d: (7, true), e: vec![1, 2], f: [3, 4], s: Shape::Rect { w: 1, h: 2 } };
    key.hash(&mut Trace::default()); { let mut t = Trace::default(); key.hash(&mut t); t.finish(); }
    { let mut t = Trace::default(); (Shape::Dot, Shape::Circle(4)).hash(&mut t); "ab".hash(&mut t); vec!["q"].hash(&mut t); VecDeque::from([1i32]).hash(&mut t); BTreeMap::from([(1u8, false)]).hash(&mut t); ().hash(&mut t); Box::new(5i32).hash(&mut t); [Shape::Dot][..].hash(&mut t); 5u128.hash(&mut t); std::cmp::Ordering::Less.hash(&mut t); Hash::hash_slice(&[1i32, 2], &mut t); t.finish(); }
    println!("{:x} {:x} {:x}", std_hash(&key), std_hash(&[1u8, 2, 3]), std_hash(&("a", 1u64)));
    // iteration order is the table's
    let mut m: FxMap<u32, &str> = FxMap::default(); println!("{}", m.capacity());
    for i in 0..20 { m.insert(i * 7, "v"); if [1, 3, 4, 8, 15].contains(&i) { println!("{} {:?}", m.capacity(), m.keys().collect::<Vec<_>>()); } }
    for i in (0..20).step_by(2) { m.remove(&(i * 7)); } println!("{} {} {:?}", m.len(), m.capacity(), m.iter().map(|(k, _)| *k).collect::<Vec<_>>());
    for i in 100..112 { m.insert(i, "w"); } println!("{} {:?}", m.capacity(), m.keys().collect::<Vec<_>>());
    m.retain(|k, v| { *v = "r"; k % 3 != 0 }); m.shrink_to_fit(); println!("{} {:?}", m.capacity(), m);
    let words = "it was the best of times it was the worst of times it was the age of wisdom"; let mut wc: HashMap<&str, i32, BuildHasherDefault<Fnv>> = HashMap::with_capacity_and_hasher(5, Default::default());
    for w in words.split(' ') { *wc.entry(w).or_insert(0) += 1; } println!("{:?} {}", wc, wc.capacity()); match wc.entry("age") { Entry::Occupied(mut e) => { *e.get_mut() += 10; println!("{:?}", e.remove_entry()); } Entry::Vacant(_) => {} }
    println!("{:?}", wc.clone().into_iter().filter(|(_, n)| *n > 1).collect::<HashMap<_, _, BuildHasherDefault<Fx>>>()); println!("{:?}", wc.drain().map(|(k, _)| k.len()).collect::<Vec<_>>()); println!("{}", wc.is_empty());
    let a: FnvSet<i32> = (1..12).collect(); let b: FnvSet<i32> = [3, 30, 9, 90, 11].into_iter().collect(); println!("{:?} {:?}", a, b);
    println!("{:?} {:?} {:?} {:?}", a.intersection(&b).collect::<Vec<_>>(), a.union(&b).collect::<Vec<_>>(), b.difference(&a).collect::<Vec<_>>(), a.symmetric_difference(&b).count()); println!("{:?} {}", &a & &b, a == a.iter().rev_order());
    let mut s = HashMap::with_hasher(Seeded { seed: 99 }); s.insert("one", 1); s.insert("two", 2); s.insert("three", 3); println!("{:?} {}", s, s.hasher().hash_one("one")); if let Some(v) = s.get_mut("two") { *v = 22; } println!("{:?}", s["two"]); println!("{:?}", s.remove("zip"));
    let mut c = HashMap::new(); c.insert(CaseLess("Hello".into()), 1); *c.entry(CaseLess("HELLO".into())).or_insert(0) += 5; println!("{} {:?}", c.len(), c.get(&CaseLess("hello".into())));
    println!("{:?} {:?}", count::<RandomState>("hello"), count::<BuildHasherDefault<Fnv>>("hello")); let r = RandomState::new(); println!("{} {}", r.hash_one(5) == r.hash_one(5), r.hash_one("a") == r.hash_one("b"));
    let h2: HashMap<String, Vec<i32>, BuildHasherDefault<DefaultHasher>> = [("x".to_string(), vec![1]), ("y".to_string(), vec![2]), ("z".to_string(), vec![])].into_iter().collect(); println!("{:?} {:?}", h2, h2.get("y"));
}
trait Rev { fn rev_order(self) -> FnvSet<i32>; }
impl<'a, I: Iterator<Item = &'a i32>> Rev for I { fn rev_order(self) -> FnvSet<i32> { let mut v: Vec<i32> = self.copied().collect(); v.reverse(); v.into_iter().collect() } }
