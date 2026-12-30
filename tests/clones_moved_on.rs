#![allow(warnings)]
// Clones of an enum that share an object: replaced, swapped, taken, given to functions and threads, and changed there.
use std::{mem, collections::*};
#[derive(Clone, Debug, PartialEq)] enum E { A(Vec<i32>), B { s: String, n: i32 }, N }
#[derive(Clone, Debug, PartialEq)] enum F { A(Vec<i32>), B(E, i32), N }
#[derive(Clone, Debug, PartialEq)] enum G { A(Vec<i32>, i32), N } #[derive(Clone, Debug, PartialEq, Default)] enum H { A(Vec<i32>), #[default] N } #[derive(Clone, Debug)] enum I { A(P), N } #[derive(Clone, Debug)] struct P { v: Vec<i32>, n: i32 } #[derive(Clone, Debug)] enum J { A(Vec<i32>), B(Box<J>), N }
impl E { fn part(&mut self) -> Option<&mut Vec<i32>> { if let E::A(v) = self { Some(v) } else { None } } fn n(&mut self) -> &mut i32 { match self { E::B { n, .. } => n, _ => panic!() } } fn into(self) -> Vec<i32> { match self { E::A(v) => v, _ => vec![] } } }
impl H { fn into(self) -> Vec<i32> { match self { H::A(v) => v, _ => vec![] } } fn take(&mut self) -> Vec<i32> { mem::take(self).into() } } impl I { fn own(self) -> P { let I::A(p) = self else { panic!() }; p } } impl J { fn deep(self) -> J { match self { J::B(b) => b.deep(), J::A(mut v) => { v.push(9); J::A(v) } j => j } } }
fn parts(g: G) -> (Vec<i32>, i32) { if let G::A(v, n) = g { return (v, n); } (vec![], 0) }
fn main() {
  let mut a = E::A(vec![1]); let b = a.clone(); a.part().unwrap().push(2); println!("{a:?} {b:?}"); let mut c = E::B { s: "x".into(), n: 1 }; let d = c.clone(); *c.n() += 5; mem::swap(c.n(), &mut 9); println!("{c:?} {d:?}"); let mut z = b.clone(); mem::swap(&mut a, &mut z); println!("{a:?} {b:?} {z:?}"); let mut v = b.clone().into(); v.push(7); println!("{v:?} {b:?}");
  let mut f = F::B(E::A(vec![3]), 1); let g = f.clone(); if let F::B(e, _) = &mut f { *e = E::N; } println!("{f:?} {g:?}"); let F::B(e, _) = g.clone() else { return }; let mut e2 = e.clone(); if let E::A(v) = &mut e2 { v.clear(); } println!("{e2:?} {e:?} {g:?}");
  let g = G::A(vec![4], 2); let (mut v, n) = parts(g.clone()); v.push(n); println!("{v:?} {g:?}"); let mut l = vec![g.clone(); 2]; l[0] = G::N; l.push(g.clone()); let (mut v, _) = parts(l.remove(1)); v.clear(); println!("{l:?} {g:?}");
  let mut h = H::A(vec![5]); let k = h.clone(); let mut v = h.take(); v.push(1); println!("{h:?} {k:?} {v:?}"); let mut m: HashMap<i32, H> = HashMap::from([(1, k.clone())]); let mut v = m.remove(&1).unwrap().into(); v[0] = 0; println!("{k:?}"); m.insert(2, k.clone()); let mut v = m.get(&2).cloned().unwrap().into(); v.push(1); v = m.get_mut(&2).unwrap().take(); v.push(2); println!("{m:?} {k:?}"); let mut o = Some(k.clone()); let mut v = o.take().unwrap_or_default().into(); v.push(3); let mut r = [k.clone(), H::N]; r.swap(0, 1); let [_, x] = r; let mut v = x.into(); v.push(4); println!("{k:?}");
  let i = I::A(P { v: vec![6], n: 1 }); let mut p = i.clone().own(); p.v.push(1); p.n = 2; let P { v: mut w, .. } = i.clone().own(); w.push(3); let mut q = i.clone().own().v; q.push(4); let f = |i: I| match i { I::A(P { mut v, .. }) => { v.push(5); v } _ => vec![] }; println!("{:?} {i:?} {p:?} {w:?} {q:?}", f(i.clone()));
  let j = J::B(Box::new(J::B(Box::new(J::A(vec![7]))))); println!("{:?} {j:?}", j.clone().deep()); let mut j2 = j.clone(); while let J::B(b) = j2 { j2 = *b; } if let J::A(mut v) = j2 { v.push(8); println!("{v:?} {j:?}"); }
  let t = std::thread::spawn({ let j = j.clone(); move || j.deep() }); println!("{:?} {j:?}", t.join().unwrap());
}
