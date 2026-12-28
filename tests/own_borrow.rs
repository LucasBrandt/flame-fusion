use std::borrow::Borrow; use std::collections::{HashMap, HashSet, BTreeMap}; use std::hash::{Hash, Hasher};
#[derive(Debug, Clone)] struct Name { b: [u8; 8], n: usize }
impl Name { fn new(s: &str) -> Name { let mut b = [0; 8]; b[..s.len()].copy_from_slice(s.as_bytes()); Name { b, n: s.len() } } fn s(&self) -> &str { std::str::from_utf8(&self.b[..self.n]).unwrap() } }
impl Hash for Name { fn hash<H: Hasher>(&self, h: &mut H) { self.s().hash(h) } }
impl PartialEq for Name { fn eq(&self, o: &Name) -> bool { self.s() == o.s() } } impl Eq for Name {}
impl PartialOrd for Name { fn partial_cmp(&self, o: &Name) -> Option<std::cmp::Ordering> { Some(self.cmp(o)) } }
impl Ord for Name { fn cmp(&self, o: &Name) -> std::cmp::Ordering { self.s().cmp(o.s()) } }
impl Borrow<str> for Name { fn borrow(&self) -> &str { self.s() } }
fn main() {
    let mut m = HashMap::new(); m.insert(Name::new("ab"), 1); m.insert(Name::new("cd"), 2);
    println!("{} {:?} {:?} {}", m["ab"], m.get("cd"), m.get("x"), m.contains_key(&Name::new("ab")));
    *m.get_mut("ab").unwrap() += 5; println!("{:?} {}", m.remove("ab"), m.contains_key("ab"));
    let s: HashSet<Name> = [Name::new("q")].into_iter().collect(); println!("{} {:?}", s.contains("q"), s.get("q").map(|n| n.n));
    let mut b = BTreeMap::new(); b.insert(Name::new("k"), 7); b.insert(Name::new("l"), 8);
    println!("{} {:?}", b["k"], b.get("l")); println!("{:?} {:?}", b.remove("m"), b.remove("k"));
}
