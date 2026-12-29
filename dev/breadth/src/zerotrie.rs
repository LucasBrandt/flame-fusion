//# zerotrie = { version = "0.2", features = ["alloc"] }
use zerotrie::{ZeroTrieExtendedCapacity, ZeroTrieSimpleAscii};
fn main() {
    let t: ZeroTrieSimpleAscii<Vec<u8>> = [("abc", 1), ("abd", 20), ("x", 300)].into_iter().collect();
    println!("{:?} {:?} {}", t.get("abd"), t.get("ab"), t.byte_len());
    println!("{:?}", t.iter().collect::<Vec<_>>());
    const S: ZeroTrieSimpleAscii<[u8; 10]> = ZeroTrieSimpleAscii::from_sorted_str_tuples(&[("bar", 2), ("foo", 1)]);
    println!("{:?}", S.get("foo"));
    println!("{:?}", ZeroTrieExtendedCapacity::from_store(b"\x80").get("").is_some());
}
