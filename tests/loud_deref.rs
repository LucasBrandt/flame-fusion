// deref_mut runs when something is changed through a smart pointer, and only then.
use std::cell::Cell;
use std::ops::{Deref, DerefMut, Index, IndexMut};
#[derive(Default)]
struct Watched<T> { value: T, reads: Cell<u32>, writes: u32 }
impl<T> Deref for Watched<T> {
    type Target = T;
    fn deref(&self) -> &T { self.reads.set(self.reads.get() + 1); &self.value }
}
impl<T> DerefMut for Watched<T> {
    fn deref_mut(&mut self) -> &mut T { self.writes += 1; &mut self.value }
}
impl<T> Watched<T> {
    fn new(value: T) -> Self { Watched { value, reads: Cell::new(0), writes: 0 } }
    fn told(&mut self) -> (u32, u32) { (self.reads.replace(0), std::mem::take(&mut self.writes)) }
}
#[derive(Default, Debug, Clone, PartialEq)]
struct Doc { title: String, lines: Vec<String>, at: (i32, i32), tag: Option<u8> }
impl Doc {
    fn len(&self) -> usize { self.lines.len() }
    fn push(&mut self, s: &str) -> &mut Self { self.lines.push(s.to_string()); self }
}
struct Grid(Vec<i32>);
impl Index<usize> for Grid { type Output = i32; fn index(&self, i: usize) -> &i32 { &self.0[i] } }
impl IndexMut<usize> for Grid { fn index_mut(&mut self, i: usize) -> &mut i32 { &mut self.0[i] } }
fn rename(d: &mut Doc, to: &str) { d.title = to.into(); }
fn main() {
    let mut d = Watched::new(Doc::default());
    d.title = "a".into(); println!("assign "); println!("  {:?}", d.told());
    d.at.0 += 5; println!("compound "); println!("  {:?}", d.told());
    d.push("x").push("y"); println!("method "); println!("  {:?}", d.told());
    println!("{} ", d.len()); println!("  {:?}", d.told());
    let n = d.at.0 + d.lines.len() as i32; println!("{n} "); println!("  {:?}", d.told());
    rename(&mut d, "b"); println!("coerced "); println!("  {:?}", d.told());
    { let t = &mut d.title; t.push('!'); } println!("borrowed "); println!("  {:?}", d.told());
    { let t = &d.title; println!("{t}"); } println!("shared "); println!("  {:?}", d.told());
    d.lines[0].push('z'); println!("indexed "); println!("  {:?}", d.told());
    for l in d.lines.iter_mut() { l.push('.'); } println!("iter_mut "); println!("  {:?}", d.told());
    if let Some(x) = &mut d.tag { *x = 1; } println!("pattern "); println!("  {:?}", d.told());
    d.tag = Some(3); if let Some(x) = d.tag.as_mut() { *x += 1; } println!("{:?} ", d.tag); println!("  {:?}", d.told());
    *d = Doc::default(); println!("replaced "); println!("  {:?}", d.told());
    let old = std::mem::replace(&mut *d, Doc { at: (1, 2), ..Doc::default() }); println!("{old:?} "); println!("  {:?}", d.told());
    let c = d.clone(); println!("{} ", c == *d); println!("  {:?}", d.told());
    let mut n = Watched::new(1i32); *n += 1; *n = *n * 5; println!("{} ", *n); println!("  {:?}", n.told());
    let mut v = Watched::new(vec![3, 1, 2]); v.sort(); v[0] = 9; println!("{:?} ", *v); println!("  {:?}", v.told());
    let mut g = Watched::new(Grid(vec![1, 2])); g[1] += 3; println!("{} ", g[1]); println!("  {:?}", g.told());
    let mut w = Watched::new(Watched::new(Doc::default())); w.at.1 = 7; println!("{:?}", w.told()); println!("{:?}", w.value.told());
    println!("{} ", w.at.1); println!("  {:?}", w.told());
    let mut b = Box::new(Watched::new(5u8)); **b += 1; println!("{} ", **b); println!("  {:?}", b.told());
}
