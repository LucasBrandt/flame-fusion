// edition: 2021
// Boxes of numbers and enums in lists, maps, options, patterns and trait objects, in a program that wants to know where one is.
#![allow(warnings)]
use std::collections::*;
use std::fmt::Debug;
use std::ops::*;
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
enum E { #[default] A, B(i32), C { x: Box<i32>, y: Option<Box<E>> } }
#[derive(Debug, Clone, PartialEq, Default)]
struct S { a: Box<u8>, b: Vec<Box<char>>, c: Option<Box<E>>, d: (Box<bool>, [Box<i64>; 2]) }
trait Sh { fn area(&self) -> i32; fn grow(&mut self); fn eat(self: Box<Self>) -> String; }
impl Sh for i32 { fn area(&self) -> i32 { *self } fn grow(&mut self) { *self += 1 } fn eat(self: Box<Self>) -> String { format!("ate {self}") } }
impl Sh for E { fn area(&self) -> i32 { match self { E::A => 0, E::B(n) => *n, E::C { x, y } => **x + y.as_ref().map_or(0, |e| e.area()) } } fn grow(&mut self) { *self = E::C { x: Box::new(self.area()), y: Some(Box::new(std::mem::take(self))) } } fn eat(self: Box<Self>) -> String { format!("{:?}", *self) } }
fn swap<T>(a: &mut Box<T>, b: &mut Box<T>) { std::mem::swap(a, b) }
fn swap_in<T>(a: &mut Box<T>, b: &mut Box<T>) { std::mem::swap(&mut **a, &mut **b) }
fn main() {
    let first = Box::new(5); let place: *const i32 = &*first; let moved = first; println!("{}", place == &*moved as *const i32);
    let mut v: Vec<Box<i32>> = (1..6).map(Box::new).collect();
    for b in v.iter_mut() { **b *= 2; }
    for b in &mut v { *b = Box::new(**b + 1); }
    v.sort_by(|a, b| b.cmp(a)); println!("{:?} {}", v, v.iter().map(|b| **b).sum::<i32>());
    v.sort(); v.dedup(); println!("{:?} {:?} {:?}", v.binary_search(&Box::new(5)), v.contains(&Box::new(7)), v.iter().max());
    let total: i32 = v.iter().map(|b| b.as_ref()).sum(); println!("{total}");
    if let [a, .., z] = &mut v[..] { swap(a, z); println!("{a} {z}"); swap_in(a, z); println!("{a} {z}"); **a += 100; }
    if let Some(l) = v.last_mut() { **l = 77 } println!("{v:?}");
    let mut m: HashMap<Box<i32>, Box<E>> = HashMap::new();
    m.insert(Box::new(1), Box::new(E::B(4))); *m.entry(Box::new(1)).or_default() = Box::new(E::A); m.get_mut(&1).unwrap().grow();
    println!("{:?} {:?}", m, m.get(&Box::new(1)).map(|e| e.area()));
    let mut b: BTreeMap<Box<char>, Box<i32>> = "hello".chars().map(|c| (Box::new(c), Box::new(c as i32))).collect();
    for (k, x) in b.iter_mut() { **x -= **k as i32 - 1; } println!("{:?} {:?}", b, b.range(Box::new('f')..).next());
    let hs: BTreeSet<Box<E>> = [E::B(3), E::A, E::B(1)].into_iter().map(Box::new).collect(); println!("{hs:?}");
    let mut s = S { a: Box::new(3), b: vec![Box::new('x')], c: Some(Box::new(E::C { x: Box::new(1), y: None })), d: (Box::new(true), [Box::new(1), Box::new(2)]) };
    let t = s.clone(); *s.a += 1; *s.b[0] = 'y'; *s.d.0 = !*s.d.0; *s.d.1[1] <<= 3;
    if let Some(e) = &mut s.c { if let E::C { x, y } = &mut **e { **x += 5; *y = Some(Box::new(E::B(**x))); } }
    println!("{s:?} {t:?} {} {:?}", s == t, S::default());
    let S { a, b: bb, c, d: (d0, [d1, d2]) } = s; println!("{a} {bb:?} {c:?} {d0} {d1} {d2}");
    let mut d: Vec<Box<dyn Sh>> = vec![Box::new(3), Box::new(E::B(2))]; for x in &mut d { x.grow(); x.grow(); } println!("{:?}", d.iter().map(|x| x.area()).collect::<Vec<_>>()); println!("{:?}", d.into_iter().map(|x| x.eat()).collect::<Vec<_>>());
    let o: Option<Box<i32>> = Some(Box::new(4)); let q = o.as_deref().copied(); let w = o.as_ref().map(|b| **b + 1); println!("{q:?} {w:?} {:?}", o.clone().map(|b| *b).unwrap_or_default());
    let mut o = o; if let Some(x) = o.as_deref_mut() { *x = 9 } println!("{o:?} {:?} {:?}", o.take(), o);
    let r: Result<Box<i32>, Box<char>> = Err(Box::new('q')); println!("{:?} {}", r, match &r { Ok(n) => **n, Err(c) => **c as i32 });
    let bx = Box::new(Box::new(E::B(6))); let E::B(n) = **bx else { return }; println!("{n} {}", bx.area());
    let mut f: Box<i32> = Default::default(); let g = &mut f; **g += 1; let h: &mut i32 = g; *h += 1; println!("{f} {}", *f + 1);
    let mut arr = [Box::new(1), Box::new(2), Box::new(3)]; arr.swap(0, 2); arr.reverse(); arr.rotate_left(1); println!("{arr:?} {}", arr.iter().fold(0, |a, b| a * 10 + **b));
    let l = Box::leak(Box::new(8)); *l += 1; println!("{l}"); let raw = Box::into_raw(Box::new(3)); unsafe { *raw += 1; println!("{}", *Box::from_raw(raw)); }
    let z: Vec<i32> = vec![Box::new(3), Box::new(1)].into_iter().map(|b| *b).collect(); println!("{z:?}");
    let bs: Box<[Box<u8>]> = vec![Box::new(1u8), Box::new(2)].into(); println!("{:?} {:?}", bs, bs.iter().rev().collect::<Vec<_>>());
    let c = std::cell::RefCell::new(Box::new(2)); **c.borrow_mut() += 3; let old = c.replace(Box::new(0)); println!("{old} {c:?}");
    let (mut p, mut q) = (Box::new(1), Box::new(2)); (p, q) = (q, p); println!("{p} {q} {}", if p > q { *p } else { *q });
    let k = std::iter::successors(Some(Box::new(1)), |b| (**b < 50).then(|| Box::new(**b * 3))).map(|b| b.to_string()).collect::<Vec<_>>().join("-"); println!("{k}");
}
