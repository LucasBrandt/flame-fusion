// exit: 101
use std::ops::{Deref, DerefMut, Index, IndexMut};
#[derive(Debug, Clone, PartialEq)]
enum V { Null, N(i64), A(Vec<V>), O(Vec<(String, V)>) }
trait Ix { fn get<'a>(&self, v: &'a V) -> &'a V; fn put<'a>(&self, v: &'a mut V) -> &'a mut V; }
static NULL: V = V::Null;
impl Ix for usize {
    fn get<'a>(&self, v: &'a V) -> &'a V { match v { V::A(l) => l.get(*self).unwrap_or(&NULL), _ => &NULL } }
    fn put<'a>(&self, v: &'a mut V) -> &'a mut V { match v { V::A(l) => l.get_mut(*self).unwrap_or_else(|| panic!("no {}", self)), _ => panic!("not a list: {:?}", v) } }
}
impl Ix for &str {
    fn get<'a>(&self, v: &'a V) -> &'a V { match v { V::O(l) => l.iter().find(|p| p.0 == *self).map_or(&NULL, |p| &p.1), _ => &NULL } }
    fn put<'a>(&self, v: &'a mut V) -> &'a mut V {
        if let V::Null = v { *v = V::O(vec![]); }
        match v { V::O(l) => { if !l.iter().any(|p| p.0 == *self) { l.push((self.to_string(), V::Null)); } &mut l.iter_mut().find(|p| p.0 == *self).unwrap().1 } _ => panic!("no key {}", self) }
    }
}
impl<I: Ix> Index<I> for V { type Output = V; fn index(&self, i: I) -> &V { i.get(self) } }
impl<I: Ix> IndexMut<I> for V { fn index_mut(&mut self, i: I) -> &mut V { i.put(self) } }
impl V { fn list(&mut self) -> Option<&mut Vec<V>> { match self { V::A(l) => Some(l), _ => None } } fn take(&mut self) -> V { std::mem::replace(self, V::Null) } }
struct Doc { root: V }
enum E { L(Vec<i32>), R(Vec<i32>) }
impl Deref for E { type Target = Vec<i32>; fn deref(&self) -> &Vec<i32> { match self { E::L(v) | E::R(v) => v } } }
impl DerefMut for E { fn deref_mut(&mut self) -> &mut Vec<i32> { match self { E::L(v) => { let v = std::mem::take(v); *self = E::R(v); self } E::R(v) => v } } }
impl E { fn side(&self) -> char { match self { E::L(_) => 'l', E::R(_) => 'r' } } }
struct H { e: E }
fn main() {
    let mut v = V::Null;
    v["a"]["b"] = V::N(1);
    v["l"] = V::A(vec![V::N(1), V::Null]);
    v["l"][1]["deep"] = V::N(5);
    v["l"].list().unwrap().push(V::N(9));
    let t = v["l"][0].take();
    println!("{:?} {:?}", t, v);
    let mut d = Doc { root: v };
    d.root["l"][2] = V::N(3);
    if let V::N(n) = &mut d.root["a"]["b"] { *n += 1; }
    let r = &mut d;
    r.root["z"] = r.root["a"].clone();
    let q = &mut r.root;
    q["y"] = V::N(0);
    println!("{:?} {:?}", d.root, d.root["l"][7]["x"]);
    let mut e = E::L(vec![1]);
    e.push(2);
    println!("{} {:?}", e.side(), *e);
    let mut h = H { e: E::L(vec![1]) };
    h.e.push(2); h.e[0] = 7;
    println!("{} {:?}", h.e.side(), *h.e);
    let r = &mut h.e; *r = E::L(vec![5]); r.push(6);
    println!("{} {:?}", h.e.side(), *h.e);
    d.root["a"][0] = V::Null;
}
