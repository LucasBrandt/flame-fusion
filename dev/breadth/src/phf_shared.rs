//# phf_shared = "0.14"
use phf_shared::{displace, get_index, hash};
fn main() {
    let h = hash("hello", &7);
    println!("{:?}", get_index(&h, &[(1, 2), (3, 4)], 10));
    println!("{}", displace(1, 2, 3, 4));
    let k = hash(&(5u32, 'c'), &1);
    println!("{} {} {}", k.g, k.f1, k.f2);
}
