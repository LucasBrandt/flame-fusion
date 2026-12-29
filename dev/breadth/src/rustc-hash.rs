//# rustc-hash = "2"
use rustc_hash::{FxBuildHasher, FxHashMap, FxHashSet, FxHasher};
use std::hash::{BuildHasher, Hash, Hasher};
fn main() {
    let mut map: FxHashMap<u32, u32> = FxHashMap::default();
    map.insert(22, 44);
    map.insert(1, 2);
    println!("{:?} {}", map.get(&22), map.len());
    let mut h = FxHasher::default();
    "hello world".hash(&mut h);
    (1u8, 2u64).hash(&mut h);
    println!("{:x}", h.finish());
    println!("{:x}", FxBuildHasher.hash_one([1u32, 2, 3]));
    println!("{}", ["a", "b", "a"].into_iter().collect::<FxHashSet<_>>().len());
}
