// Counting in maps by way of `entry`, where somebody asks for capacities and numbers have addresses.
use std::collections::{BTreeMap, HashMap};
use std::hash::{BuildHasherDefault, DefaultHasher};
#[derive(Debug, Default)] struct Loud(u8); impl Drop for Loud { fn drop(&mut self) { println!("drop {}", self.0) } }
fn main() {
    let mut g: HashMap<(u32, u32), u32> = HashMap::new(); let mut caps = vec![];
    for i in 0..60u32 { for (x, y) in [(i % 40, 1), (3, i % 2)] { *g.entry((x, y)).or_default() += 1; } if caps.last() != Some(&g.capacity()) { caps.push(g.capacity()); } }
    println!("{caps:?} {} {} {}", g.len(), g[&(3, 1)], g[&(39, 1)]);
    let mut b: BTreeMap<String, i64> = BTreeMap::new(); for w in "a b a c b a".split(' ') { *b.entry(w.to_string()).or_insert(1) *= 3; *b.entry(w.into()).or_insert(0) -= 1; } println!("{b:?}");
    let mut h: HashMap<u8, f64, BuildHasherDefault<DefaultHasher>> = HashMap::default(); for i in 0..9 { *h.entry(i % 2).or_insert(0.0) += 0.5; } println!("{} {} {}", h[&0], h[&1], h.capacity());
    let mut s: HashMap<&str, u8> = HashMap::with_capacity(4); *s.entry("x").or_insert(0) += 255;
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| *s.entry("x").or_insert(0) += 1)); println!("{} {:?} {}", r.is_err(), s, s.capacity());
    let one = s.get_mut("x").unwrap(); let p: *mut u8 = one; unsafe { *p = 4; } *s.entry("x").or_insert(0) |= 3; println!("{}", s["x"]);
    let mut d: HashMap<u8, Loud> = HashMap::new(); d.entry(1).or_default().0 += 5; d.insert(1, Loud(9)); println!("{d:?}");
    let mut v = vec![1u8; 3]; v.reserve_exact(5); println!("{}", v.capacity());
}
