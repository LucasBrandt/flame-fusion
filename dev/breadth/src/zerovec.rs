//# zerovec = { version = "0.11", features = ["alloc"] }
use zerovec::{ZeroMap, ZeroVec, VarZeroVec};
fn main() {
    let bytes: &[u8] = &[0xD3, 0, 0x19, 1, 0xA5, 1, 0xCD, 1];
    let z: ZeroVec<u16> = ZeroVec::parse_bytes(bytes).unwrap();
    println!("{:?} {:?} {:?}", z, z.get(2), z.binary_search(&281));
    let v = VarZeroVec::<str>::from(&["a", "bcd", ""]);
    println!("{} {:?} {:?}", v.len(), v.get(1), v.as_bytes());
    let mut m: ZeroMap<u32, str> = ZeroMap::new();
    m.insert(&2, "two");
    m.insert(&1, "one");
    println!("{:?} {:?}", m, m.get(&1));
}
