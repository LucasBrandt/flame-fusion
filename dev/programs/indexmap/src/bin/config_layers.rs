//! Layered configuration where key order matters: removal, ranges, merging.
use indexmap::{Equivalent, IndexMap};
use std::collections::{BTreeMap, HashMap};
use std::process::ExitCode;

type Config = IndexMap<String, Value>;

#[derive(Debug, Clone, PartialEq)]
enum Value {
    Int(i64),
    Text(String),
    Table(Config),
}
impl From<i64> for Value {
    fn from(n: i64) -> Self { Value::Int(n) }
}
impl From<&str> for Value {
    fn from(s: &str) -> Self { Value::Text(s.into()) }
}

fn table<const N: usize>(entries: [(&str, Value); N]) -> Config {
    entries.into_iter().map(|(k, v)| (k.to_string(), v)).collect()
}

fn merge(base: &mut Config, layer: Config) {
    for (k, v) in layer {
        match (base.get_mut(&k), v) {
            (Some(Value::Table(old)), Value::Table(new)) => merge(old, new),
            (Some(slot), v) => *slot = v,
            (None, v) => {
                base.insert(k, v);
            }
        }
    }
}

fn dump(c: &Config, indent: usize) {
    for (k, v) in c {
        match v {
            Value::Table(t) => {
                println!("{:indent$}[{k}]", "");
                dump(t, indent + 2);
            }
            Value::Int(n) => println!("{:indent$}{k} = {n}", ""),
            Value::Text(s) => println!("{:indent$}{k} = {s:?}", ""),
        }
    }
}

#[derive(Hash)]
struct Dotted<'a>(&'a str, u8);

#[derive(Debug, Hash, PartialEq, Eq)]
struct Owned(String, u8);
impl Equivalent<Owned> for Dotted<'_> {
    fn equivalent(&self, key: &Owned) -> bool {
        self.0 == key.0 && self.1 == key.1
    }
}

fn main() -> ExitCode {
    let mut config = table([
        ("name", "demo".into()),
        ("port", 80.into()),
        ("db", Value::Table(table([("host", "localhost".into()), ("pool", 5.into())]))),
        ("debug", 0.into()),
    ]);
    let user = table([("port", 8080.into()), ("db", Value::Table(table([("pool", 20.into()), ("tls", 1.into())]))), ("theme", "dark".into())]);
    merge(&mut config, user);
    dump(&config, 0);
    println!("-- two ways to remove");
    let mut a = config.clone();
    let mut b = config.clone();
    println!("{:?} {:?}", a.swap_remove("name"), b.shift_remove("name"));
    println!("swap:  {:?}\nshift: {:?}", a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>());
    println!("same content: {}, same order: {}", a == b, a.iter().eq(b.iter()));
    println!("{:?} {:?}", a.shift_remove_full("missing"), a.shift_remove_index(1).map(|(k, _)| k));
    println!("popped {:?}", b.pop());
    println!("-- ranges");
    let mut n: IndexMap<i32, i32> = (1..=10).map(|x| (x, x * x)).collect();
    println!("{:?} {:?}", n.get_range(2..4), n.get_range(8..20));
    println!("drained {:?}", n.drain(..3).collect::<Vec<_>>());
    n.retain(|k, v| k % 2 == 0 || { *v = -*v; *k > 6 });
    println!("{n:?}");
    let tail = n.split_off(3);
    println!("{n:?} | {tail:?} | {:?}", n.as_slice().values().sum::<i32>());
    let mut other = tail.clone();
    n.append(&mut other);
    println!("after append: {} and {}", n.len(), other.len());
    println!("splice out {:?}", n.splice(1..3, [(100, 1), (4, 0)]).collect::<Vec<_>>());
    println!("{n:?}");
    n.truncate(2);
    println!("{:?} insert_full {:?} {:?}", n, n.clone().insert_full(4, 7), n.clone().insert_full(5, 7));
    println!("{:?} {:?}", n.shift_insert(0, 55, 5), n.insert_before(1, 66, 6));
    println!("{n:?} sorted insert {:?}", n.insert_sorted(60, 0));
    println!("-- conversions");
    let from_array = IndexMap::from([("z", 1), ("a", 2)]);
    let std_map: HashMap<_, _> = from_array.clone().into_iter().collect();
    println!("agrees with HashMap: {}, sorted {:?}", from_array.iter().all(|(k, v)| std_map.get(k) == Some(v)), from_array.iter().collect::<BTreeMap<_, _>>());
    println!("slices differ: {}", from_array.as_slice() == IndexMap::<_, _>::from([("a", 2), ("z", 1)]).as_slice());
    let composite: IndexMap<Owned, &str> = [(Owned("a.b".into(), 1), "first"), (Owned("a.b".into(), 2), "second")].into();
    println!("{:?} {:?}", composite.get(&Dotted("a.b", 2)), composite.contains_key(&Dotted("a", 1)));

    let missing: Vec<_> = ["name", "db", "secret", "license"].into_iter().filter(|k| !config.contains_key(*k)).collect();
    if !missing.is_empty() {
        eprintln!("missing keys: {missing:?}");
        return ExitCode::from(missing.len() as u8);
    }
    ExitCode::SUCCESS
}
