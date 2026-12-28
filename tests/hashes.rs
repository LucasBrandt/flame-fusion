use std::any::Any;
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::hash::{Hash, Hasher};
#[derive(Debug, Clone, Eq)]
struct Caseless(String);
impl PartialEq for Caseless {
    fn eq(&self, o: &Self) -> bool {
        self.0.to_lowercase() == o.0.to_lowercase()
    }
}
impl Hash for Caseless {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.0.to_lowercase().hash(h);
    }
}
#[derive(Hash)]
struct Rec {
    id: u32,
    tag: Option<char>,
    name: String,
    xs: Vec<u8>,
}
#[derive(Hash)]
enum E {
    A,
    B(i64),
}
fn h<T: Hash>(t: &T) -> u64 {
    let mut s = DefaultHasher::new();
    t.hash(&mut s);
    s.finish()
}
struct Temp(f64);
impl fmt::Display for Temp {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if let Some(p) = f.precision() {
            write!(f, "{:.*}C", p, self.0)
        } else {
            f.pad(&format!("{}C", self.0))
        }
    }
}
struct Hidden {
    a: i32,
}
impl fmt::Debug for Hidden {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Hidden")
            .field("a", &self.a)
            .field("b", &"x")
            .finish()
    }
}
fn what(x: &dyn Any) -> String {
    if let Some(n) = x.downcast_ref::<i32>() {
        format!("i32 {n}")
    } else if let Some(s) = x.downcast_ref::<String>() {
        format!("string {s}")
    } else if x.is::<u8>() {
        "u8".into()
    } else {
        "unknown".into()
    }
}
fn main() {
    let mut s = HashSet::new();
    s.insert(Caseless("Ab".into()));
    println!(
        "{} {}",
        s.insert(Caseless("aB".into())),
        s.contains(&Caseless("AB".into()))
    );
    let mut m = HashMap::new();
    *m.entry(Caseless("x".into())).or_insert(0) += 1;
    *m.entry(Caseless("X".into())).or_insert(0) += 1;
    println!("{:?}", m.values().collect::<Vec<_>>());
    println!("{} {} {}", h(&1u32), h(&"hello"), h(&String::from("hello")));
    println!(
        "{} {} {}",
        h(&(1u8, 'c', true)),
        h(&Rec {
            id: 1,
            tag: Some('z'),
            name: "n".into(),
            xs: vec![1, 2]
        }),
        h(&E::B(-1)) == h(&E::A)
    );
    println!("{}", h(&vec!["a", "b"]));
    println!("[{:>8}] [{:.1}] [{}]", Temp(21.55), Temp(21.55), Temp(1.0));
    println!("{:?} {:#?}", Hidden { a: 1 }, Hidden { a: 2 });
    println!(
        "{} {} {} {}",
        what(&5i32),
        what(&"s".to_string()),
        what(&5u8),
        what(&1.0)
    );
    println!("{:>6.2?}|{:?}|{:#?}", vec![1.0, 2.5], (1,), Some((1, "a")));
    println!("{:x} {:#b} {:o} {:X}", -1i8, 5u8, 64, 255u8);
}
