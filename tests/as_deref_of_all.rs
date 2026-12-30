// `as_deref` through an Rc, an Arc, a Cow, a Ref, a lock and through a Deref of the program's: what comes out is a reference to what is in there.
use std::{ops::*, rc::Rc, sync::Arc, borrow::Cow, cell::RefCell};
#[derive(Debug, Clone, PartialEq)] struct B { n: i32 } #[derive(Debug)] struct W(B); impl Deref for W { type Target = B; fn deref(&self) -> &B { print!("d "); &self.0 } } impl DerefMut for W { fn deref_mut(&mut self) -> &mut B { print!("dm "); &mut self.0 } }
fn see(b: Option<&B>) -> i32 { b.map_or(0, |b| b.n) } fn s(x: Option<&str>) -> usize { x.map_or(0, str::len) } fn l(x: Option<&[i32]>) -> usize { x.unwrap_or(&[]).len() }
fn main() {
  let a = Some(Rc::new(B { n: 1 })); let b = Some(Arc::new(B { n: 2 })); let w = Some(W(B { n: 3 })); let bx = Some(Box::new(B { n: 4 })); let c: Option<Cow<B>> = Some(Cow::Owned(B { n: 5 }));
  println!("{} {} {} {} ", see(a.as_deref()), see(b.as_deref()), see(w.as_deref()), see(bx.as_deref()));
  println!("{:?} {:?} {:?}", a.as_deref(), w.as_deref(), a.as_deref() == Some(&B { n: 1 })); println!("{:?}", a.as_deref().map(|b| b.clone())); println!("{:?}", b.as_deref().cloned()); println!("{:?}", w.as_deref().cloned());
  let x = w.as_deref(); println!("{:?}", x.unwrap().n + x.unwrap().n);
  let t = Some(Rc::new(String::from("ab"))); println!("{:?} {}", t.as_deref().map(|s| s.len()), t.as_deref().is_some()); let u = Some(String::from("abc")); println!("{} {:?}", s(u.as_deref()), u.as_deref()); let v = Some(vec![1, 2]); println!("{} {:?}", l(v.as_deref()), v.as_deref()); let r: Option<Rc<str>> = Some("xy".into()); println!("{} {:?}", s(r.as_deref()), r.as_deref()); let q: Option<Rc<[i32]>> = Some(vec![1].into()); println!("{}", l(q.as_deref()));
  let mut w2 = Some(W(B { n: 6 })); if let Some(b) = w2.as_deref_mut() { b.n += 1; } println!("{:?}", w2); let mut b2 = Some(Box::new(5)); *b2.as_deref_mut().unwrap() += 1; println!("{:?} {:?}", b2, b2.as_deref()); let mut s2 = Some(String::from("q")); s2.as_deref_mut().map(|s| s.make_ascii_uppercase()); println!("{:?}", s2);
  let e: Result<Rc<B>, String> = Ok(Rc::new(B { n: 8 })); println!("{:?} {}", e.as_deref(), e.as_deref().map(|b| b.n).unwrap()); let e: Result<W, i32> = Err(3); println!("{:?}", e.as_deref());
  let cell = Some(RefCell::new(B { n: 9 })); let g = cell.as_ref().map(|c| c.borrow()); println!("{:?}", g.as_deref()); let mut g2 = Some(Rc::new(RefCell::new(3))); println!("{}", g2.as_deref().unwrap().borrow()); if let Some(c) = g2.as_deref() { *c.borrow_mut() += 1; } println!("{:?}", g2.as_deref());
  let z = c.as_deref().unwrap(); println!("{}", z.n); let n: Option<Rc<Rc<B>>> = Some(Rc::new(Rc::new(B { n: 1 }))); let m: &Rc<B> = n.as_deref().unwrap(); println!("{} {}", m.n, Rc::strong_count(m)); let o = a.as_deref().or(b.as_deref()).or(w.as_deref()).or(None); println!("{o:?}"); let ls = [a.as_deref(), b.as_deref(), w.as_deref()]; println!("{:?}", ls.iter().flatten().map(|b| b.n).sum::<i32>());
}
