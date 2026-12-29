#![allow(deprecated)]
// SipHasher, deprecated and still there.
use std::hash::*;
fn main() { let mut h = SipHasher::new(); println!("{:x}", h.finish()); h.write(b"hello"); println!("{:x}", h.finish()); h.write_u32(7); (1u8, "abc", [1u16, 2]).hash(&mut h); println!("{:x}", h.finish());
 let mut k = SipHasher::new_with_keys(1, u64::MAX); for i in 0..20u8 { k.write_u8(i); print!("{:x} ", k.clone().finish()); } println!("{}", std::any::type_name::<SipHasher>());
 let b = BuildHasherDefault::<SipHasher>::default(); println!("{:x}", b.hash_one("x")); let mut m = std::collections::HashMap::with_hasher(b); m.insert(1, 2); println!("{:?}", m.get(&1)); }
