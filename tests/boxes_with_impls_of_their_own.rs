// edition: 2021
// Boxes of enums and numbers with impls of their own, in arenas, iterators, threads, statics and trees.
#![allow(warnings)]
use std::collections::*;
use std::fmt::{self, Debug, Display};
use std::hash::{Hash, Hasher};
use std::ops::*;
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex, RwLock, OnceLock, mpsc};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)] enum D { L, R, N(i8) }
trait W { fn w(&self) -> String; fn m(&mut self) -> String { let s = self.w(); format!("dm {s}") } fn by(self) -> String where Self: Sized { format!("by {}", self.w()) } fn bx(self: Box<Self>) -> String; }
impl W for i32 { fn w(&self) -> String { format!("i{self}") } fn m(&mut self) -> String { *self += 1; format!("mi{self}") } fn bx(self: Box<Self>) -> String { format!("bi{}", *self + 1) } }
impl W for D { fn w(&self) -> String { format!("d{self:?}") } fn m(&mut self) -> String { let o = *self; *self = D::N(3); format!("md{o:?}{self:?}") } fn bx(self: Box<Self>) -> String { format!("bd{self:?}") } }
impl W for Box<D> { fn w(&self) -> String { format!("box-d{:?}", **self) } fn m(&mut self) -> String { **self = D::R; let r = (**self).m(); *self = Box::new(D::N(9)); format!("mbd {r} {self:?}") } fn bx(self: Box<Self>) -> String { format!("bbd{:?}", **self) } }
impl<T: W + ?Sized> W for &mut T { fn w(&self) -> String { format!("mut {}", (**self).w()) } fn m(&mut self) -> String { format!("mm {}", (**self).m()) } fn bx(self: Box<Self>) -> String { format!("bmut {}", self.w()) } }
impl<T: W> W for Vec<T> { fn w(&self) -> String { self.iter().map(|x| x.w()).collect::<Vec<_>>().join("+") } fn m(&mut self) -> String { self.iter_mut().map(|x| x.m()).collect::<Vec<_>>().join("*") } fn bx(self: Box<Self>) -> String { self.into_iter().map(|x| Box::new(x).bx()).collect() } }
impl<T: W> W for Option<T> { fn w(&self) -> String { self.as_ref().map_or("none".into(), |x| x.w()) } fn m(&mut self) -> String { match self { Some(x) => x.m(), None => "mnone".into() } } fn bx(self: Box<Self>) -> String { match *self { Some(x) => Box::new(x).bx(), None => "-".into() } } }
fn g<T: W>(x: &T) -> String { x.w() } fn gm<T: W>(x: &mut T) -> String { x.m() } fn gb<T: W>(x: T) -> String { x.by() } fn gx<T: W>(x: T) -> String { Box::new(x).bx() } fn dy(x: &dyn W) -> String { x.w() } fn dm(x: &mut dyn W) -> String { x.m() } fn all<T: W>(mut x: T) -> String { format!("{}|{}|{}|{}|{}", g(&x), gm(&mut x), dy(&x), dm(&mut x), gx(x)) }
impl Add<Box<D>> for Box<i32> { type Output = Box<i32>; fn add(self, o: Box<D>) -> Box<i32> { Box::new(*self + match *o { D::N(k) => k as i32, _ => 100 }) } }
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)] struct Key { a: Box<i32>, b: Option<Box<D>>, c: Vec<Box<u8>> }
struct Tree { val: Box<i32>, kids: Vec<Rc<Tree>>, up: Option<Weak<Tree>> }
#[derive(Default, Debug)] struct Arena { items: Vec<Box<i32>>, seen: BTreeMap<Box<i32>, Vec<Box<i32>>> }
impl Arena { fn add(&mut self, n: i32) -> &mut i32 { self.items.push(Box::new(n)); self.items.last_mut().unwrap() } fn ptr(&self, i: usize) -> *const i32 { &*self.items[i] } }
impl Index<usize> for Arena { type Output = Box<i32>; fn index(&self, i: usize) -> &Box<i32> { &self.items[i] } } impl IndexMut<usize> for Arena { fn index_mut(&mut self, i: usize) -> &mut Box<i32> { &mut self.items[i] } }
impl FromIterator<Box<i32>> for Arena { fn from_iter<I: IntoIterator<Item = Box<i32>>>(i: I) -> Self { let mut a = Arena::default(); a.items.extend(i); a } } impl IntoIterator for Arena { type Item = Box<i32>; type IntoIter = std::vec::IntoIter<Box<i32>>; fn into_iter(self) -> Self::IntoIter { self.items.into_iter() } }
struct It(Box<i32>); impl Iterator for It { type Item = Box<i32>; fn next(&mut self) -> Option<Box<i32>> { *self.0 -= 1; if *self.0 < 0 { None } else { Some(self.0.clone()) } } }
fn low(b: Box<i32>) -> usize { Box::into_raw(b) as usize } struct Big<const N: usize>([Box<i32>; N]);
fn may(n: i32) -> Result<Box<i32>, Box<dyn std::error::Error>> { if n < 0 { Err("neg")? } let k: i32 = "12".parse()?; Ok(Box::new(n + k)) }
static ONCE: OnceLock<Box<i32>> = OnceLock::new(); thread_local! { static TL: std::cell::RefCell<Box<i32>> = std::cell::RefCell::new(Box::new(1)); }
fn main() {
  println!("{}", all(5)); println!("{}", all(D::L)); println!("{}", all(Box::new(D::L))); println!("{}", all(vec![Box::new(D::L), Box::new(D::N(1))])); println!("{}", all(Some(Box::new(D::N(4)))));
  let mut b = Box::new(D::L); println!("{} {} {b:?}", all(&mut b), all(&mut *b)); let mut n = Box::new(3); println!("{} {n}", all(&mut *n)); let x: Box<dyn W> = Box::new(b); println!("{} {}", x.w(), x.bx()); let x: Box<dyn W> = n; println!("{} {}", x.w(), x.bx());
  println!("{}", Box::new(4) + Box::new(D::N(2)) + Box::new(D::L)); let k = Key { a: Box::new(1), b: Some(Box::new(D::R)), c: vec![Box::new(3)] }; let mut k2 = k.clone(); *k2.a = 0; if let Some(d) = k2.b.as_mut() { **d = D::N(1) } println!("{:?} {:?} {}", k.cmp(&k2), k2, HashSet::from([k.clone(), k.clone(), k2.clone()]).len());
  let mut a = Arena::default(); *a.add(3) += 1; a.add(7); let p = a.ptr(0); a.add(9); for _ in 0..50 { a.add(0); } println!("{} {}", p == a.ptr(0), unsafe { *p }); a.items.truncate(3); *a[1] += 1; a[2] = Box::new(-1); a.items.swap(0, 1); println!("{:?} {}", a, unsafe { *p }); println!("{}", p == &*a.items[1] as *const i32); a.seen.entry(Box::new(1)).or_default().push(Box::new(5)); for (k, v) in &mut a.seen { for x in v { **x += **k } } println!("{:?}", a.seen); println!("{:?}", a.into_iter().rev().collect::<Arena>().items);
  println!("{:?} {}", It(Box::new(4)).collect::<Vec<_>>(), It(Box::new(5)).zip(It(Box::new(3))).map(|(a, b)| *a * *b).sum::<i32>()); println!("{}", low(Box::new(1)) % 4); let Big([a, b]) = Big([Box::new(1), Box::new(2)]); println!("{a}{b}");
  println!("{:?} {:?} {}", may(1), may(-1).map_err(|e| e.to_string()), may(3).unwrap()); println!("{} {}", ONCE.get_or_init(|| Box::new(6)), ONCE.get().unwrap()); TL.with(|t| **t.borrow_mut() += 4); println!("{}", TL.with(|t| t.borrow().clone()));
  let leaf = Rc::new(Tree { val: Box::new(3), kids: vec![], up: None }); let t = Rc::new_cyclic(|w| Tree { val: Box::new(1), kids: vec![leaf, Rc::new(Tree { val: Box::new(5), kids: vec![], up: Some(w.clone()) })], up: None }); println!("{} {}", t.kids.iter().map(|k| *k.val).sum::<i32>(), t.kids[1].up.as_ref().unwrap().upgrade().unwrap().val);
  let m = Arc::new(Mutex::new(Box::new(0))); let hs: Vec<_> = (0..3).map(|i| { let m = Arc::clone(&m); std::thread::spawn(move || { **m.lock().unwrap() += i; Box::new(i) }) }).collect(); let r: Vec<Box<i32>> = hs.into_iter().map(|h| h.join().unwrap()).collect(); println!("{r:?} {}", m.lock().unwrap()); let (tx, rx) = mpsc::channel(); tx.send(Box::new(D::R)).unwrap(); drop(tx); println!("{:?}", rx.iter().collect::<Vec<Box<D>>>());
  let mut v = vec![Box::new(1), Box::new(2), Box::new(3), Box::new(4)]; v.retain_mut(|b| { **b *= 2; **b != 4 }); println!("{v:?}"); let d: Vec<_> = v.drain(1..).collect(); println!("{d:?} {v:?}"); v.extend(d); v.insert(1, Box::new(0)); println!("{:?} {:?} {:?}", v.chunks(2).map(|c| *c[0]).collect::<Vec<_>>(), v.iter().rev().skip_while(|b| ***b > 6).collect::<Vec<_>>(), v.split_first()); let q = v.iter().map(|b| &**b as *const i32).collect::<Vec<_>>(); v.reverse(); println!("{}", q.iter().rev().zip(&v).all(|(p, b)| *p == &**b as *const i32));
  let mut s: [Option<Box<D>>; 2] = [None, Some(Box::new(D::L))]; s.swap(0, 1); if let [Some(x), y] = &mut s { *y = Some(std::mem::replace(x, Box::new(D::N(7)))); } println!("{s:?}"); let mut l = &mut s[0]; if let Some(b) = l { **b = D::R; } println!("{:?}", s.concat_()); let f: fn(i32) -> Box<i32> = Box::new; println!("{}", f(3));
}
trait C { fn concat_(&self) -> String; } impl C for [Option<Box<D>>; 2] { fn concat_(&self) -> String { self.iter().flatten().map(|b| format!("{b:?}")).collect() } }
