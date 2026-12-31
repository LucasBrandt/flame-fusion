// Nothing else says `extra`, or what this wants of std.
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
pub fn hello() {
    let (mut a, mut b) = (DefaultHasher::new(), DefaultHasher::new());
    extra::seldom().hash(&mut a);
    "seldom".hash(&mut b);
    println!("{} {}", extra::seldom(), a.finish() == b.finish());
}
