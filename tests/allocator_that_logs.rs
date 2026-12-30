// A global allocator that writes down whatever is asked of it, when, and in which order: Vec, Box, `alloc` and what std itself needs.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
extern "C" { fn write(fd: i32, p: *const u8, n: usize) -> isize; }
fn say(what: &[u8], a: usize, b: usize) {
    let mut t = [b' '; 40]; let mut n = 0;
    for c in what { t[n] = *c; n += 1; }
    for x in [a, b] { let mut d = 100000000; while d > 0 { t[n] = b'0' + (x / d % 10) as u8; n += 1; d /= 10; } n += 1; }
    t[n] = b'\n';
    unsafe { write(2, t.as_ptr(), n + 1); }
}
struct S; static N: AtomicUsize = AtomicUsize::new(0); static LIVE: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for S {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { N.fetch_add(1, SeqCst); LIVE.fetch_add(l.size(), SeqCst); say(b"alloc ", l.size(), l.align()); System.alloc(l) }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { LIVE.fetch_sub(l.size(), SeqCst); say(b"free  ", l.size(), l.align()); System.dealloc(p, l) }
}
#[global_allocator] static A: S = S;

fn f(n: usize) -> u8 { say(b"f ", n, 0); if n == 9 { panic!() } 1 }
#[derive(Clone)] struct T(u8); impl Drop for T { fn drop(&mut self) { say(b"T ", self.0 as usize, 0) } }
fn order() {
    let b = Box::new(f(1)); say(b"boxnew ", 0, 0);
    let v = vec![f(2), f(3)]; say(b"vec ", 0, 0);
    let w = vec![f(4); f(5) as usize]; say(b"rep ", 0, 0);
    let z = vec![f(6); 0]; say(b"rep0 ", 0, 0);
    let t = vec![T(1); 3]; say(b"repT ", 0, 0);
    let t0 = vec![T(1); 0]; say(b"repT0 ", 0, 0);
    let a = Vec::from([f(7), 2]); say(b"from ", 0, 0);
    let c = v[..1].to_vec(); say(b"tovec ", 0, 0);
    let s = c.into_boxed_slice(); let s2 = s.clone(); say(b"boxslice ", 0, 0); let sv = s2.into_vec(); let sv = Vec::from(sv.into_boxed_slice());say(b"back ", 0, 0);
    let mut g = Vec::with_capacity(10); g.push(1u16); let g2 = g.clone(); let bs = g.into_boxed_slice(); say(b"shrunk ", 0, 0);
    let e: Vec<u8> = Vec::with_capacity(4); let e = e.into_boxed_slice(); say(b"emptied ", 0, 0);
    let u = Box::new(()); let i = Box::<[u8]>::from(&[1u8, 2][..]); say(b"unit ", 0, 0);
    let mut cl = vec![1u8, 2, 3]; cl.clone_from(&vec![1, 2, 3, 4, 5]); say(b"clonefrom ", 0, 0);
    say(b"end ", 0, 0);
}

use std::fmt;
struct Loud(Vec<u16>);
impl fmt::Display for Loud { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { let b = Box::new(self.0.len()); write!(f, "<{} {}>", b, N.load(SeqCst)) } }
#[derive(Debug, Clone, PartialEq)] struct Node { v: i32, next: Option<Box<Node>> }
fn list(n: i32) -> Option<Box<Node>> { if n == 0 { None } else { Some(Box::new(Node { v: n, next: list(n - 1) })) } }
fn grow(n: usize) -> Vec<Vec<u8>> { let mut all = Vec::new(); for i in 0..n { all.push(vec![i as u8; i]); } all }
struct Tree<T> { l: Option<Box<Tree<T>>>, r: Option<Box<Tree<T>>>, x: T }
impl<T: PartialOrd + Copy> Tree<T> { fn new(x: T) -> Self { Tree { l: None, r: None, x } }
  fn put(&mut self, x: T) { let side = if x < self.x { &mut self.l } else { &mut self.r }; match side { Some(t) => t.put(x), None => *side = Some(Box::new(Tree::new(x))) } }
  fn walk(&self, out: &mut Vec<T>) { if let Some(l) = &self.l { l.walk(out) } out.push(self.x); if let Some(r) = &self.r { r.walk(out) } } }
fn main() {
    order();
    println!("{}", Loud(vec![1, 2, 3]));
    let l = list(3); println!("{:?} {}", l, l == l.clone());
    let g = grow(6); println!("{} {:?}", g.len(), g.iter().map(|v| v.len()).sum::<usize>());
    let mut t = Tree::new(5); for x in [3, 8, 1, 4, 9] { t.put(x); }
    let mut out = Vec::with_capacity(2); t.walk(&mut out); println!("{:?} {}", out, LIVE.load(SeqCst));
    let b = out.into_boxed_slice(); let mut v = b.into_vec(); v.insert(1, 7); v.remove(0); v.truncate(2); v.shrink_to_fit(); eprintln!("{:?} {}", v, v[0]);
    for x in v { print!("{x} "); }
    println!();
    let mut b = Box::new(5); *b += 1; let n = *b; let p = Box::into_raw(b); let q = unsafe { Box::from_raw(p) }; println!("{} {}", n, q);
    unsafe { let l = Layout::from_size_align(24, 8).unwrap(); let p = std::alloc::alloc_zeroed(l); p.write(3); let p = std::alloc::realloc(p, l, 48); println!("{} {}", *p, *p.add(1)); std::alloc::dealloc(p, Layout::from_size_align(48, 8).unwrap()); }
    let node = *list(2).unwrap(); println!("{}", node.v);
    println!("{} {}", N.load(SeqCst), LIVE.load(SeqCst));
}
