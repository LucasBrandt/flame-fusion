use std::collections::{HashMap, HashSet, BTreeMap};
use std::rc::Rc; use std::sync::Arc;
fn main() {
    let m: HashMap<Rc<str>, i32> = HashMap::from([(Rc::from("a"), 1)]);
    println!("{} {:?} {}", m["a"], m.get("a"), m.contains_key("b"));
    let mut m: HashMap<Arc<String>, i32> = HashMap::new(); m.insert(Arc::new("k".into()), 2);
    println!("{:?} {:?}", m.get(&"k".to_string()).copied(), m.remove(&"k".to_string()));
    let s: HashSet<Rc<Vec<u8>>> = [Rc::new(vec![1]), Rc::new(vec![1])].into(); println!("{} {}", s.len(), s.contains(&vec![1]));
    let b: BTreeMap<Rc<str>, i32> = BTreeMap::from([(Rc::from("b"), 1), (Rc::from("a"), 3)]);
    println!("{} {:?} {:?}", b["b"], b.get("a"), b.first_key_value());
    let mut c: HashMap<std::borrow::Cow<str>, i32> = HashMap::new(); c.insert("q".into(), 1); c.insert(String::from("o").into(), 2); println!("{:?} {:?} {}", c.get("q"), c.get("o"), c["o"]);
    let mut t: HashMap<Arc<str>, Vec<i32>> = HashMap::new(); for w in ["x", "y", "x"] { t.entry(Arc::from(w)).or_default().push(1); if let Some(v) = t.get_mut(w) { v.push(2); } } println!("{:?} {}", t["x"], t.len());
}
