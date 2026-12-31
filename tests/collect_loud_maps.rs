// `Result<HashMap<K, V>, E>` and the like, collected from items with destructors: what is put aside, and when.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
#[derive(Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Clone)]
struct Loud(u8, &'static str);
impl Drop for Loud {
    fn drop(&mut self) { println!("  drop {}{}", self.0, self.1); }
}
fn made(n: u8, name: &'static str, bad: u8) -> Result<(u8, Loud), String> {
    if n == bad { Err(format!("bad {}", n)) } else { Ok((n % 2, Loud(n, name))) }
}
fn main() {
    println!("a map");
    let m: Result<BTreeMap<u8, Loud>, String> = (1..5).map(|n| made(n, "a", 9)).collect();
    println!("{:?}", m);
    drop(m);
    println!("a map that fails");
    let m = (1..3).map(|n| made(n, "b", 2)).collect::<Result<HashMap<_, _>, _>>();
    println!("{:?}", m.map(|m| m.len()));
    println!("a hash map");
    let m = [1, 3].iter().map(|n| made(*n, "c", 2).ok()).collect::<Option<HashMap<_, _>>>();
    println!("{:?}", m);
    println!("sets");
    let s: Option<HashSet<Loud>> = [4, 4].iter().map(|n| Some(Loud(*n, "d"))).collect();
    println!("{:?}", s);
    let s: Option<BTreeSet<Loud>> = [6, 5].iter().map(|n| if *n == 5 { None } else { Some(Loud(*n, "e")) }).collect();
    println!("{:?}", s);
    println!("both");
    let both: Result<(HashMap<u8, Loud>, Vec<Loud>), String> = (1..4).map(|n| made(n, "f", 9).map(|p| (p, Loud(n, "g")))).collect();
    println!("{:?}", both.map(|(m, v)| (m.len(), v.len())));
    println!("end");
}
