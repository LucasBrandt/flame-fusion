// BuildHasher as a trait object.
use std::hash::*; use std::collections::HashMap;
struct B; impl BuildHasher for B { type Hasher = DefaultHasher; fn build_hasher(&self) -> DefaultHasher { DefaultHasher::new() } }
fn main() { let r: &dyn BuildHasher<Hasher = DefaultHasher> = &RandomState::new(); let mut h = r.build_hasher(); h.write_u8(1); h.finish();
  let b: &dyn BuildHasher<Hasher = DefaultHasher> = &B; let mut h = b.build_hasher(); h.write_u8(1); println!("{}", h.finish());
  let mut m: HashMap<i32, i32, BuildHasherDefault<DefaultHasher>> = Default::default(); m.insert(1, 2); println!("{:?} {}", m, m.hasher().hash_one(5)); }
