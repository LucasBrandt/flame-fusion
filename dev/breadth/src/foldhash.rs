//# foldhash = "0.2"
use foldhash::{fast, quality, HashMap, HashMapExt};
use std::hash::BuildHasher;
fn main() {
    let mut m = HashMap::new();
    m.insert(1, "one");
    m.insert(2, "two");
    println!("{:?} {}", m.get(&2), m.len());
    let s = fast::FixedState::with_seed(42);
    println!("{:x} {:x}", s.hash_one("hello"), s.hash_one(12u64));
    println!("{:x}", quality::FixedState::default().hash_one([1u8; 40]));
}
