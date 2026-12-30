// Every mention of a constant is a value of its own, also where a pattern, a field or a method takes something out of it.
#![allow(warnings)]
#[derive(Clone, Debug, PartialEq)] enum E { N, A(Vec<i32>), B(String, [i32; 2]), S { p: P } }
#[derive(Clone, Debug, PartialEq)] struct P { l: Vec<i32>, a: [i32; 2], t: (Vec<i32>, i32) }
#[derive(Debug)] enum F { A(Vec<i32>), B(String) }
const KE: E = E::A(vec![]); const KB: E = E::B(String::new(), [1, 2]); const KP: P = P { l: vec![], a: [1, 2], t: (vec![], 3) }; const KS: E = E::S { p: KP };
const KF: F = F::A(Vec::new()); const KT: (Vec<i32>, String) = (Vec::new(), String::new()); const KO: Option<Vec<i32>> = Some(Vec::new()); const KA: [Vec<i32>; 2] = [Vec::new(), Vec::new()]; const KR: Result<String, i32> = Ok(String::new());
struct Q; impl Q { const F: F = F::B(String::new()); const O: Option<(Vec<i32>, i32)> = Some((vec![], 1)); }
trait T { const D: E = E::A(vec![]); fn go() { if let E::A(mut v) = Self::D { v.push(1); print!("{v:?}"); } if let E::A(mut v) = Self::D { v.push(1); println!("{v:?}"); } } } impl T for i32 {} impl T for u8 { const D: E = E::B(String::new(), [1, 2]); }
fn main() { for _ in 0..2 {
  if let E::A(mut v) = KE { v.push(1); print!("{v:?}"); }
  match KB { E::B(mut s, mut a) => { s.push('x'); a[0] += 1; print!("{s} {a:?}"); } _ => {} }
  let E::A(mut v) = KE else { return }; v.push(2); print!("{v:?}");
  let P { mut l, mut a, t: (mut x, mut y) } = KP; l.push(1); a[1] = 9; x.push(3); y += 1; print!("{l:?} {a:?} {x:?} {y}");
  match KP { P { mut l, .. } => l.push(5) }
  match KP.t { (mut l, n) if n > 2 => l.push(5), _ => {} }
  let mut l = KP.l; l.push(6); let mut l = KP.t.0; l.push(7); let mut a = KP.a; a[0] = 7;
  if let E::S { mut p } = KS { p.l.push(1); p.a[0] = 6; p.t.1 += 2; } if let E::S { p: P { mut l, .. } } = KS { l.push(1); }
  match KF { F::A(mut v) => { v.push(1); println!("{v:?}"); } F::B(_) => {} }
  if let F::B(mut s) = Q::F { s.push('q'); print!("{s}"); } if let Some((mut v, mut n)) = Q::O { v.push(n); n += 1; print!("{v:?}{n}"); }
  let (mut v, mut s) = KT; v.push(1); s.push('t'); let mut v = KT.0; v.push(8);
  if let Some(mut v) = KO { v.push(1); print!("{v:?}"); } let mut v = KO.unwrap(); v.push(1); print!("{v:?}"); KO.unwrap().push(1); KO.as_mut().unwrap().push(3);
  let [mut a, mut b] = KA; a.push(1); b.push(2); print!("{a:?}{b:?}"); for mut a in KA { a.push(1); print!("{a:?}"); } match KA { [mut a, _] => { a.push(4); print!("{a:?}"); } } let mut a = KA.into_iter().next().unwrap(); a.push(5);
  if let Ok(mut s) = KR { s.push('r'); print!("{s}"); } while let Ok(mut s) = KR { s.push('r'); print!("{s}"); break; }
  if let E::A(ref mut v) = KE { v.push(7); print!("{v:?}"); } if let E::A(v) = &mut KE { v.push(8); print!("{v:?}"); } KP.l.push(4); KP.a[0] = 4;
  let f = |e: E| if let E::A(mut v) = e { v.push(9); print!("{v:?}"); }; f(KE); f(KE);
  let mut whole = KE; if let E::A(v) = &mut whole { v.push(3); } print!("{whole:?}"); let mut w = Some(KP); w.as_mut().unwrap().l.push(5);
  <i32 as T>::go(); <u8 as T>::go();
  println!("{KE:?} {KB:?} {KP:?} {KS:?} {KF:?} {KT:?} {KO:?} {KA:?} {KR:?} {:?} {:?}", Q::F, Q::O);
} }
