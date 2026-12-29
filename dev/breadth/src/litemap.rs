//# litemap = "0.8"
use litemap::LiteMap;
fn main() {
    let mut map = LiteMap::new_vec();
    map.insert(3, "c");
    map.insert(1, "a");
    println!("{:?} {:?}", map.insert(1, "A"), map.get(&1));
    println!("{map:?} {:?}", map.first());
    println!("{:?}", map.remove(&3));
    let m: LiteMap<&str, i32> = [("x", 1), ("a", 2)].into_iter().collect();
    println!("{:?}", m.iter().map(|(k, v)| format!("{k}{v}")).collect::<Vec<_>>());
}
