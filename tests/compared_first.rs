// `name == "def"` before anything has said what `name` is: what comes later does, and a type can be compared with others.
use std::borrow::Cow;
#[derive(Debug, Clone)]
enum Ir { S(String), N }
impl From<Ir> for String { fn from(t: Ir) -> String { match t { Ir::S(s) => s, Ir::N => "-".to_string() } } }
struct Named { name: String }
fn pick(mut all: Vec<Ir>) -> Option<Named> {
    let name = all.remove(0).into();
    if name == "def" { None } else { Some(Named { name: name }) }
}
fn swapped(x: Ir) -> String {
    let name = x.into();
    if "def" == name { return String::new() }
    name
}
#[derive(Debug, Default)]
struct Tag(String);
impl PartialEq<str> for Tag { fn eq(&self, o: &str) -> bool { println!("  own eq"); self.0.eq_ignore_ascii_case(o) } }
impl PartialEq<&str> for Tag { fn eq(&self, o: &&str) -> bool { println!("  own eq &"); self.0.eq_ignore_ascii_case(o) } }
impl From<&str> for Tag { fn from(s: &str) -> Tag { Tag(s.to_string()) } }
impl From<&str> for Named { fn from(s: &str) -> Named { Named { name: s.to_string() } } }
fn take(t: Tag) -> usize { t.0.len() }
fn list(v: Vec<u8>) -> usize { v.capacity().min(1) + v.len() }
fn text(c: Cow<str>) -> bool { matches!(c, Cow::Borrowed(_)) }
fn main() {
    println!("{:?}", pick(vec![Ir::S("def".into())]).is_none());
    println!("{:?}", pick(vec![Ir::S("abc".into())]).unwrap().name);
    println!("{:?} {:?}", swapped(Ir::N), swapped(Ir::S("def".into())));
    let t = "DEF".into();
    println!("{}", t == "def");
    println!("{}", t != "de");
    println!("{}", take(t));
    let t = Default::default();
    println!("{}", t == *"def");
    println!("{}", take(t));
    let v = [1, 2].into();
    println!("{} {}", v == [1, 2], v == &[1, 3][..]);
    println!("{}", list(v));
    let c = "x".into();
    println!("{} {}", c == "x", c == String::from("y"));
    println!("{}", text(c));
    let mut last = None;
    for w in ["a", "b", "b"] {
        if last == Some(w) { println!("twice {}", w); }
        last = Some(w);
    }
}
