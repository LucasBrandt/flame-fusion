// What is taken out of a HashMap or HashSet belongs to whoever took it, and can be changed.
use std::collections::*;
fn t(n: &str, f: impl FnOnce() -> String + std::panic::UnwindSafe) { println!("{n} {:?}", std::panic::catch_unwind(f).ok()); }
fn m() -> HashMap<String, i32> { let mut m = HashMap::new(); let k = String::from("k"); m.insert(k, 1); m }
fn s() -> HashSet<String> { let mut m = HashSet::new(); let mut k = String::new(); k.push('k'); m.insert(k); m }
struct W { s: String } impl W { fn add(&mut self) { self.s.push('w'); } }
fn push(s: &mut String) -> String { s.push('!'); s.clone() }
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    t("into_keys", || { let mut v: Vec<String> = m().into_keys().collect(); push(&mut v[0]) });
    t("into_keys2", || { let mut o = String::new(); for mut k in m().into_keys() { o = push(&mut k); } o });
    t("into_iter", || { let mut o = String::new(); for (mut k, _) in m() { o = push(&mut k); } o });
    t("into_iterv", || { let mut v: Vec<(String, i32)> = m().into_iter().collect(); push(&mut v[0].0) });
    t("into_iterm", || { m().into_iter().map(|(mut k, v)| { k.push('z'); k + &v.to_string() }).collect::<String>() });
    t("into_iterf", || { let mut v: Vec<W> = m().into_iter().map(|(k, _)| W { s: k }).collect(); v[0].add(); v[0].s.clone() });
    t("fold", || { m().into_keys().reduce(|mut a, b| { a.push_str(&b); a }).map(|mut x| push(&mut x)).unwrap() });
    t("remove_entry", || { let (mut k, _) = m().remove_entry("k").unwrap(); push(&mut k) });
    t("drain", || { let mut h = m(); let mut o = String::new(); for (mut k, _) in h.drain() { o = push(&mut k); } o });
    t("extract", || { let mut h = m(); let mut v: Vec<_> = h.extract_if(|_, _| true).collect(); push(&mut v[0].0) });
    t("entry", || { let mut h = m(); let hash_map::Entry::Occupied(e) = h.entry("k".into()) else { panic!() }; let (mut k, _) = e.remove_entry(); push(&mut k) });
    t("next", || { let mut k = m().into_iter().next().unwrap().0; push(&mut k) });
    t("max", || { let mut k = m().into_iter().max_by_key(|x| x.1).unwrap(); push(&mut k.0) });
    t("invert", || { let mut i: HashMap<i32, String> = m().into_iter().map(|(k, v)| (v, k)).collect(); push(i.get_mut(&1).unwrap()) });
    t("sinto", || { let mut o = String::new(); for mut k in s() { o = push(&mut k); } o });
    t("sintov", || { let mut v: Vec<String> = s().into_iter().collect(); push(&mut v[0]) });
    t("take", || { let mut k = s().take("k").unwrap(); push(&mut k) });
    t("replace", || { let mut k = s().replace("k".into()).unwrap(); push(&mut k) });
    t("sdrain", || { let mut h = s(); let mut v: Vec<String> = h.drain().collect(); push(&mut v[0]) });
    t("sext", || { let mut h = s(); let mut v: Vec<String> = h.extract_if(|_| true).collect(); push(&mut v[0]) });
    t("clone", || { let h = m(); let mut v: Vec<String> = h.keys().cloned().collect(); push(&mut v[0]) });
    t("clonei", || { let h = m(); let mut v: Vec<(String, i32)> = h.iter().map(|(a, b)| (a.clone(), *b)).collect(); push(&mut v[0].0) });
    t("bintos", || { let b: BTreeSet<String> = s().into_iter().collect(); let mut k = b.into_iter().next().unwrap(); push(&mut k) });
    t("bmap", || { let b: BTreeMap<String, i32> = m().into_iter().collect(); let mut k = b.into_iter().next().unwrap(); push(&mut k.0) });
    t("tuplekey", || { let mut h: HashMap<(String, i32), i32> = HashMap::new(); h.insert(("a".into(), 1), 1); let mut v: Vec<_> = h.into_keys().collect(); push(&mut v[0].0) });
    t("boxstr", || { let mut h: HashMap<Box<str>, i32> = HashMap::new(); h.insert("a".into(), 1); let mut v: Vec<_> = h.into_keys().map(|x| x.into_string()).collect(); push(&mut v[0]) });
    t("group", || { let mut g: HashMap<String, Vec<String>> = HashMap::new(); for w in ["a", "b", "a"] { g.entry(w.to_string()).or_default().push(w.to_uppercase()); } let mut l: Vec<(String, Vec<String>)> = g.into_iter().collect(); l.sort(); for (k, v) in l.iter_mut() { k.push_str(&v.concat()); } format!("{l:?}") });
}
