use std::collections::HashMap;
// slab's key_of, and other ways from a reference to its place.
struct Entry<T> { vacant: bool, value: T }
struct Slab<T> { entries: Vec<Entry<T>> }
impl<T> Slab<T> {
  fn insert(&mut self, value: T) -> usize { self.entries.push(Entry { vacant: false, value }); self.entries.len() - 1 }
  fn get(&self, i: usize) -> Option<&T> { match self.entries.get(i) { Some(Entry { vacant: false, value }) => Some(value), _ => None } }
  fn get_mut(&mut self, i: usize) -> Option<&mut T> { match self.entries.get_mut(i) { Some(Entry { vacant: false, value }) => Some(value), _ => None } }
  fn key_of(&self, x: &T) -> usize { (x as *const T as usize - self.entries.as_ptr() as usize) / std::mem::size_of::<Entry<T>>() }
}
struct P { a: u8, b: String, c: [u32; 3] }
fn off<T, U>(base: &[T], x: &U) -> usize { x as *const U as usize - base.as_ptr() as usize }
fn main() {
  let mut s = Slab { entries: vec![] }; for i in 0..4u64 { s.insert(i * 10); }
  for i in 0..4 { println!("{}", s.key_of(s.get(i).unwrap())); }
  *s.get_mut(2).unwrap() += 1; println!("{}", s.key_of(s.get(2).unwrap()));
  let mut t = Slab { entries: vec![] }; for i in 0..4 { t.insert(format!("{i}")); } for i in 0..4 { println!("{}", t.key_of(t.get(i).unwrap())); }
  let v: Vec<P> = (0..4).map(|i| P { a: i, b: i.to_string(), c: [i as u32; 3] }).collect(); let _ = &v[0].a;
  println!("{}", off(&v, v.get(1).unwrap())); println!("{} {}", off(&v, &v.get(2).unwrap().b) % std::mem::align_of::<P>(), off(&v, &v.get(2).unwrap().c[1]) - off(&v, &v[2].c));
  println!("{}", off(&v, v.iter().max_by_key(|p| p.a).unwrap()) / std::mem::size_of::<P>()); println!("{}", off(&v, v.last().unwrap()) / std::mem::size_of::<P>());
  println!("{}", off(&v, v.binary_search_by_key(&2, |p| p.a).map(|i| &v[i]).unwrap()) / std::mem::size_of::<P>());
  let (l, r) = v.split_at(2); println!("{} {}", off(&v, &r[0]) / std::mem::size_of::<P>(), off(&v, l.first().unwrap())); let w = v.windows(2).nth(1).unwrap(); println!("{}", off(&v, &w[1]) / std::mem::size_of::<P>()); println!("{}", off(&v, v.chunks(3).last().unwrap().first().unwrap()) / std::mem::size_of::<P>());
  let g: HashMap<&str, &P> = v.iter().map(|p| (p.b.as_str(), p)).collect(); println!("{}", off(&v, g["3"]) / std::mem::size_of::<P>());
  let n = vec![1u16, 2, 3]; println!("{}", off(&n, n.get(1).unwrap())); println!("{}", off(&n, n.iter().find(|x| **x == 3).unwrap())); println!("{}", off(&n, n.iter().rev().next().unwrap())); println!("{}", off(&n, n.last().unwrap()));
}
