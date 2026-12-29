// Counting and collecting in maps, by way of their entries.
use std::collections::*;
struct C { m: HashMap<String, Vec<i32>>, n: BTreeMap<(i32, char), u32> }
impl C { fn add(&mut self, k: &str, x: i32) { self.m.entry(k.to_string()).or_default().push(x); *self.n.entry((x % 2, 'a')).or_insert(0) += x as u32; self.m.entry("z".into()).or_insert_with(Vec::new).extend([x, x]); } }
fn main() {
    let mut c = C { m: HashMap::new(), n: BTreeMap::new() };
    for i in 0..5 { c.add(if i % 2 == 0 { "a" } else { "b" }, i); }
    println!("{:?} {:?} {:?} {:?}", c.m["a"], c.m["b"], c.m["z"], c.n);
    let mut w: HashMap<&str, i64> = HashMap::new();
    for x in "a b a c".split(' ') { *w.entry(x).or_insert(0) += 1; *w.entry(x).or_insert(1) *= 3; *w.entry("q").or_default() -= 2; }
    let mut v: Vec<_> = w.into_iter().collect(); v.sort(); println!("{v:?}");
    let mut f: HashMap<u8, f64> = HashMap::new(); *f.entry(1).or_insert(0.0) += 0.5; *f.entry(1).or_insert(0.0) += 0.5; println!("{f:?}");
    let mut g: HashMap<i32, HashMap<i32, String>> = HashMap::new(); g.entry(1).or_default().entry(2).or_default().push_str("hey"); g.entry(1).or_default().entry(2).or_default().push('!'); println!("{g:?}");
    let mut b: HashMap<u8, u8> = HashMap::new(); let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { for _ in 0..3 { *b.entry(7).or_insert(0) += 100; } })); println!("{} {b:?}", r.is_err());
}
