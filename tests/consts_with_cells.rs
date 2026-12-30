// The same with Cells, a clone() of the program's own, and lists of the constant.
#![allow(warnings)]
use std::{cell::*, collections::*, sync::{*, atomic::*}, rc::Rc};
#[derive(Debug)] struct Own { c: Cell<i32>, v: Vec<i32> } impl Clone for Own { fn clone(&self) -> Own { println!("cloned"); Own { c: Cell::new(99), v: vec![] } } }
#[derive(Debug)] struct Plain { r: RefCell<Vec<i32>>, n: AtomicU32 }
const A: AtomicU32 = AtomicU32::new(1); const C: Cell<i32> = Cell::new(2); const R: RefCell<Vec<i32>> = RefCell::new(Vec::new()); const M: Mutex<Vec<i32>> = Mutex::new(Vec::new());
const O: OnceCell<i32> = OnceCell::new(); const OW: Own = Own { c: Cell::new(3), v: Vec::new() }; const PL: Plain = Plain { r: RefCell::new(vec![]), n: AtomicU32::new(4) };
const D: VecDeque<i32> = VecDeque::new(); const B: BTreeMap<i32, i32> = BTreeMap::new(); const S: String = String::new(); const V: Vec<String> = Vec::new();
const N: Option<Vec<i32>> = None; const NB: Option<Box<i32>> = None; const L: OnceLock<String> = OnceLock::new(); const RW: RwLock<i32> = RwLock::new(5);
fn take(mut v: Vec<String>) -> Vec<String> { v.push("t".into()); v }
fn sm(mut s: String) -> String { s.push('m'); s }
#[derive(Debug, Default)] struct Hold { v: Vec<String>, s: String, d: VecDeque<i32> }
fn main() { for _ in 0..2 {
  A.fetch_add(1, Ordering::Relaxed); print!("{:?} ", A); C.set(5); print!("{:?} ", C.get()); R.borrow_mut().push(1); print!("{:?} ", R); M.lock().unwrap().push(1); print!("{:?} ", M.lock().unwrap()); O.set(1); print!("{:?} ", O);
  let a = [A; 3]; a[0].fetch_add(5, Ordering::Relaxed); let b = [const { Cell::new(1) }; 3]; b[1].set(4); let c: [Vec<String>; 3] = [V; 3]; let mut c = c; c[1].push("c".into()); println!("{a:?} {b:?} {c:?} {A:?}");
  let mut r = [R; 2]; r[0].borrow_mut().push(5); let ms = [M; 2]; ms[1].lock().unwrap().push(3); println!("{r:?} {ms:?}");
  let o = OW; o.c.set(8); let mut o2 = OW; o2.v.push(1); OW.c.set(4); println!("{o:?} {o2:?} {OW:?}");
  let p = PL; p.r.borrow_mut().push(1); p.n.store(7, Ordering::Relaxed); PL.r.borrow_mut().push(2); println!("{p:?} {PL:?}");
  let mut d = D; d.push_back(1); let mut m = B; m.insert(1, 2); let mut s = S; s.push('x'); let mut v = V; v.push(S); v[0].push('y'); println!("{d:?} {m:?} {s} {v:?} {D:?} {B:?} {S:?} {V:?}");
  println!("{:?} {:?} {:?} {:?}", take(V), take(V), sm(S), sm(S) + "z");
  let mut h = Hold { v: V, s: S, d: D }; h.v.push("h".into()); h.s.push('h'); h.d.push_front(3); let h2 = Hold { v: V, s: S, ..Default::default() }; println!("{h:?} {h2:?}");
  let mut n = N; n.get_or_insert_with(Vec::new).push(1); let mut nb = NB; nb = Some(Box::new(2)); println!("{n:?} {nb:?} {N:?} {NB:?}");
  let l = L; l.set("l".into()); println!("{:?} {:?}", l, L.get()); *RW.write().unwrap() += 1; println!("{:?}", *RW.read().unwrap());
  let f = || V; let mut x = f(); x.push("f".into()); println!("{:?}", f()); let mut t = (V, S); t.0.push("t".into()); t.1.push('t'); let mut e = Some(V).unwrap(); e.push("e".into()); println!("{t:?} {V:?} {S:?}");
  let mut z = if t.0.len() > 0 { V } else { vec![] }; z.push("z".into()); let mut z = match 1 { 1 => S, _ => S }; z.push('z'); let mut z = { V }; z.push("b".into()); println!("{V:?} {S:?}");
  let mut q = vec![V; 2]; q[0].push("q".into()); q.push(V); q[2].push("r".into()); println!("{q:?} {V:?}"); let k = Rc::new(R); k.borrow_mut().push(4); let mut w = std::mem::take(&mut V); w.push("w".into()); let mut w = std::mem::replace(&mut q[0], V); q[0].push("n".into()); println!("{V:?} {R:?}");
  S.clone().push('c'); let mut j = V.clone(); j.push("j".into()); let mut j = S + "plus"; j.push('!'); println!("{V:?} {S:?} {j}");
} }
