use std::ops::*; use std::fmt; use std::collections::hash_map::DefaultHasher; use std::hash::{Hash, Hasher};
struct Held(Vec<i32>); impl Deref for Held { type Target = Vec<i32>; fn deref(&self) -> &Vec<i32> { &self.0 } }
struct Num(i32); impl Deref for Num { type Target = i32; fn deref(&self) -> &i32 { &self.0 } }
struct Plain(i32);
struct Wrap<T>(T); impl<T> Deref for Wrap<T> { type Target = T; fn deref(&self) -> &T { &self.0 } }
#[derive(Clone, Debug, PartialEq)] struct In(i32);
fn main() {
    let h = Held(vec![1, 2]); let mut c = h.clone(); c.push(3); println!("{c:?} {:?}", h.0);
    let r = &h; let q = r.clone(); println!("{}", q.0.len());
    let n = Num(5); println!("{} {:?} {} {}", n.to_string(), n.cmp(&7), n.max(9), n.clone() + 1);
    let mut s = DefaultHasher::new(); n.hash(&mut s); let mut t = DefaultHasher::new(); 5i32.hash(&mut t); println!("{}", s.finish() == t.finish());
    let p = &Plain(4); let p2 = p.clone(); println!("{} {}", p2.0, std::ptr::eq(p, p2));
    let w = Wrap(Wrap(In(3))); let i = w.clone(); println!("{:?} {}", i, i == w.0.0);
    let o = vec![1, 2].to_owned(); let e = h.to_owned(); println!("{} {o:?}", e.eq(&vec![1, 2]));
    let b = Box::new(Wrap(String::from("x"))); let t = b.clone(); println!("{t} {}", b.to_string());
}
