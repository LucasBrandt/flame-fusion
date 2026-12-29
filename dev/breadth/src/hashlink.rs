//# hashlink = "0.12"
use hashlink::{LinkedHashMap, LinkedHashSet, LruCache};
fn main() {
    let mut m = LinkedHashMap::new();
    for (k, v) in [("b", 1), ("a", 2), ("c", 3)] { m.insert(k, v); }
    m.to_back("b");
    println!("{m:?} {:?}", m.front());
    println!("{:?}", m.pop_back());
    *m.entry("a").or_insert(0) += 5;
    println!("{:?}", m.into_iter().rev().collect::<Vec<_>>());
    let mut c = LruCache::new(2);
    c.insert(1, 'a'); c.insert(2, 'b'); c.get(&1); c.insert(3, 'c');
    println!("{:?} {}", c.iter().collect::<Vec<_>>(), c.contains_key(&2));
    println!("{:?}", [3, 1, 3].into_iter().collect::<LinkedHashSet<_>>());
}
