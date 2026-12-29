use std::ffi::{OsStr, OsString};
#[derive(Debug, PartialEq, Eq, Clone)]
enum Key { Short(char), Long(OsString), Pos(usize) }
impl PartialEq<usize> for Key { fn eq(&self, r: &usize) -> bool { match self { Key::Pos(x) => x == r, _ => false } } }
impl PartialEq<&str> for Key { fn eq(&self, r: &&str) -> bool { match self { Key::Long(x) => x == OsStr::new(*r), _ => false } } }
impl PartialEq<char> for Key { fn eq(&self, r: &char) -> bool { match self { Key::Short(x) => x == r, _ => false } } }
struct Map(Vec<(Key, i32)>);
impl Map { fn get<K: ?Sized>(&self, k: &K) -> Option<&i32> where Key: PartialEq<K> { self.0.iter().find(|x| &x.0 == k).map(|x| &x.1) } }
fn main() {
    let m = Map(vec![(Key::Short('a'), 1), (Key::Long("long".into()), 2), (Key::Pos(3), 3)]);
    let name = String::from("long");
    let o = Some((name, 1));
    if let Some((name, _)) = o.as_ref() {
        println!("{:?}", m.get(&name.as_ref()));
        if let Some(x) = m.get(&name.as_ref()) { println!("{x}"); }
    }
    println!("{:?} {:?} {:?}", m.get(&3), m.get(&'a'), m.get(&Key::Pos(3)));
}
