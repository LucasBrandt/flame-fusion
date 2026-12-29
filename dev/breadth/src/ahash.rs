//# ahash = "0.8"
use ahash::{AHashMap, AHashSet, RandomState};
use std::hash::{BuildHasher, Hasher};
fn main() {
    let mut map: AHashMap<i32, i32> = AHashMap::new();
    map.insert(12, 34);
    println!("{:?} {:?}", map, map.get(&12));
    let s: AHashSet<_> = [1, 2, 1].into_iter().collect();
    println!("{}", s.len());
    let st = RandomState::with_seeds(1, 2, 3, 4);
    let mut h = st.build_hasher();
    h.write_u32(7);
    println!("{}", h.finish() == { let mut g = st.build_hasher(); g.write_u32(7); g.finish() });
    println!("{}", st.hash_one("a") == st.hash_one("b"));
}
