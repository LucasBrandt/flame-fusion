// The old hasher prints how far it has come.
#![allow(deprecated)]
use std::hash::{Hash, Hasher, SipHasher};
fn main() {
    let mut h = SipHasher::new_with_keys(3, 4); println!("{:?}", h);
    h.write(b"hello, world"); println!("{:?}", h);
    h.write_u8(3); 5u64.hash(&mut h); "abc".hash(&mut h); println!("{:#?} {}", h, h.finish());
}
