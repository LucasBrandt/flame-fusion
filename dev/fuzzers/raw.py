"""Programs that look at memory: raw pointers into structs, arrays, Boxes and lists, bytes of things, unions, transmute,
MaybeUninit, ManuallyDrop, NonNull, lists and arenas by hand.

Only what is plainly defined. What a function has is touched through one raw pointer `p` and what is made from it, until it is
printed and freed at the end. No byte of padding is read, and no address printed. `target/miri` (see HACKING.md) agrees.
"""
import random

HEAD = '''#![allow(warnings)]
#![allow(dangerous_implicit_autorefs)]
use std::{alloc::{self, Layout}, cell::{Cell, RefCell, UnsafeCell}, collections::{BTreeSet, HashMap}, ffi::c_void, fmt::Debug, marker::PhantomData, mem::{self, offset_of, ManuallyDrop, MaybeUninit}, ptr::{self, addr_of, addr_of_mut, NonNull}, rc::{Rc, Weak}, slice, sync::{Arc, atomic::{AtomicPtr, AtomicU32, Ordering::SeqCst}}};
fn s<T: Debug>(x: T) { print!("{x:?} "); }
#[repr(C)] #[derive(Debug, Clone, Copy, PartialEq)] struct C { a: u8, b: u32, c: u16, d: [u8; 3], e: i64 }
#[repr(C)] #[derive(Debug, Clone, Copy, PartialEq)] struct F { x: u16, y: u16, z: i32, w: [u16; 4] }
#[repr(C, packed)] #[derive(Debug, Clone, Copy, PartialEq)] struct K { a: u8, b: u32, c: u16, d: i64 }
#[repr(transparent)] #[derive(Debug, Clone, Copy, PartialEq)] struct T(u32);
#[repr(u8)] #[derive(Debug, Clone, Copy, PartialEq)] enum E { A = 1, B = 2, C = 7 }
#[repr(C)] #[derive(Clone, Copy)] union U { w: u32, i: i32, f: f32, h: [u16; 2], b: [u8; 4], t: T }
#[repr(C)] union V { s: ManuallyDrop<String>, l: ManuallyDrop<Vec<i32>>, n: u64 }
#[derive(Debug, Clone, PartialEq)] enum Z { N, I(i32), S(String), P { f: F, k: u8 } }
#[derive(Debug, Clone, PartialEq)] struct R { n: i32, s: String, v: Vec<u16>, t: (u8, i64), o: Option<i32>, f: F, z: Z, b: Box<i32> }
#[derive(Debug, Clone)] struct O { c: C, a: [C; 2], f: [F; 2], k: K, w: [u32; 4], y: [u8; 8], r: R, q: [R; 2], e: E, g: G<u8, i64>, l: [i16; 6], m: [[u16; 3]; 2], x: (i32, String), u: u64 }
#[derive(Debug, Clone, Copy, PartialEq)] struct G<A, B> { x: A, y: B }
#[derive(Debug)] struct D(i32);
impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
trait Tr { fn go(&self) -> i32; fn up(&mut self) -> i32 { self.go() } }
impl Tr for i32 { fn go(&self) -> i32 { *self + 1 } fn up(&mut self) -> i32 { *self += 5; *self } }
impl Tr for D { fn go(&self) -> i32 { self.0 } fn up(&mut self) -> i32 { self.0 += 10; self.0 } }
impl Tr for F { fn go(&self) -> i32 { self.z } fn up(&mut self) -> i32 { self.z -= 1; self.w[0] as i32 } }
impl C { fn sum(&self) -> i64 { self.a as i64 + self.b as i64 + self.e } fn bump(&mut self) -> &mut u32 { self.b = self.b.wrapping_add(1); &mut self.b } }
fn c(n: u8) -> C { C { a: n, b: n as u32 * 1000, c: n as u16 + 300, d: [n, 1, 2], e: -(n as i64) } }
fn f(n: u16) -> F { F { x: n, y: n + 1, z: -(n as i32), w: [n, 2, 3, 4] } }
fn k(n: u8) -> K { K { a: n, b: 70000 + n as u32, c: 9, d: -5 } }
fn r(n: i32) -> R { R { n, s: format!("s{n}"), v: vec![n as u16, 2], t: (3, -4), o: Some(n), f: f(6), z: Z::I(n), b: Box::new(n) } }
fn new() -> O { O { c: c(1), a: [c(2), c(3)], f: [f(4), f(5)], k: k(6), w: [7, 8, 9, 0x01020304], y: [1, 2, 3, 4, 5, 6, 7, 8], r: r(10), q: [r(11), r(12)], e: E::B, g: G { x: 1, y: 2 }, l: [1, -2, 3, -4, 5, -6], m: [[1, 2, 3], [4, 5, 6]], x: (13, "né".into()), u: 0x0807060504030201 } }
struct Node<T> { v: T, next: *mut Node<T>, prev: *mut Node<T> }
struct List<T> { head: *mut Node<T>, tail: *mut Node<T>, len: usize }
impl<T> List<T> {
  fn new() -> Self { List { head: ptr::null_mut(), tail: ptr::null_mut(), len: 0 } }
  fn push_back(&mut self, v: T) -> *mut Node<T> { let n = Box::into_raw(Box::new(Node { v, next: ptr::null_mut(), prev: self.tail })); unsafe { if self.tail.is_null() { self.head = n } else { (*self.tail).next = n } } self.tail = n; self.len += 1; n }
  fn push_front(&mut self, v: T) -> *mut Node<T> { let n = Box::into_raw(Box::new(Node { v, next: self.head, prev: ptr::null_mut() })); unsafe { if self.head.is_null() { self.tail = n } else { (*self.head).prev = n } } self.head = n; self.len += 1; n }
  unsafe fn unlink(&mut self, n: *mut Node<T>) -> T { let n = Box::from_raw(n); if n.prev.is_null() { self.head = n.next } else { (*n.prev).next = n.next } if n.next.is_null() { self.tail = n.prev } else { (*n.next).prev = n.prev } self.len -= 1; n.v }
  fn pop_front(&mut self) -> Option<T> { if self.head.is_null() { None } else { Some(unsafe { self.unlink(self.head) }) } }
  fn pop_back(&mut self) -> Option<T> { NonNull::new(self.tail).map(|n| unsafe { self.unlink(n.as_ptr()) }) }
  unsafe fn at(&self, i: usize) -> *mut Node<T> { let mut n = self.head; for _ in 0..i { n = (*n).next; } n }
  fn reverse(&mut self) { unsafe { let mut n = self.head; while !n.is_null() { let next = (*n).next; mem::swap(&mut (*n).next, &mut (*n).prev); n = next; } mem::swap(&mut self.head, &mut self.tail); } }
  fn iter(&self) -> It<'_, T> { It(self.head, PhantomData) }
}
struct It<'a, T>(*const Node<T>, PhantomData<&'a T>);
impl<'a, T> Iterator for It<'a, T> { type Item = &'a T; fn next(&mut self) -> Option<&'a T> { unsafe { let n = self.0.as_ref()?; self.0 = n.next; Some(&n.v) } } }
impl<T> Drop for List<T> { fn drop(&mut self) { while self.pop_front().is_some() {} } }
struct Buf<T> { p: NonNull<T>, cap: usize, len: usize }
impl<T> Buf<T> {
  fn new() -> Self { Buf { p: NonNull::dangling(), cap: 0, len: 0 } }
  fn grow(&mut self) { unsafe { let cap = if self.cap == 0 { 2 } else { self.cap * 2 }; let l = Layout::array::<T>(cap).unwrap(); let p = if self.cap == 0 { alloc::alloc(l) } else { alloc::realloc(self.p.as_ptr() as *mut u8, Layout::array::<T>(self.cap).unwrap(), l.size()) }; self.p = NonNull::new(p as *mut T).unwrap(); self.cap = cap; } }
  fn push(&mut self, x: T) { if self.len == self.cap { self.grow() } unsafe { self.p.as_ptr().add(self.len).write(x) } self.len += 1; }
  fn pop(&mut self) -> Option<T> { if self.len == 0 { return None } self.len -= 1; Some(unsafe { self.p.as_ptr().add(self.len).read() }) }
  fn insert(&mut self, i: usize, x: T) { assert!(i <= self.len); if self.len == self.cap { self.grow() } unsafe { let p = self.p.as_ptr().add(i); ptr::copy(p, p.add(1), self.len - i); p.write(x); } self.len += 1; }
  fn remove(&mut self, i: usize) -> T { assert!(i < self.len); self.len -= 1; unsafe { let p = self.p.as_ptr().add(i); let x = ptr::read(p); ptr::copy(p.add(1), p, self.len - i); x } }
}
impl<T> std::ops::Deref for Buf<T> { type Target = [T]; fn deref(&self) -> &[T] { unsafe { slice::from_raw_parts(self.p.as_ptr(), self.len) } } }
impl<T> std::ops::DerefMut for Buf<T> { fn deref_mut(&mut self) -> &mut [T] { unsafe { slice::from_raw_parts_mut(self.p.as_ptr(), self.len) } } }
impl<T> Drop for Buf<T> { fn drop(&mut self) { unsafe { ptr::drop_in_place(ptr::slice_from_raw_parts_mut(self.p.as_ptr(), self.len)); if self.cap > 0 { alloc::dealloc(self.p.as_ptr().cast(), Layout::array::<T>(self.cap).unwrap()) } } } }
struct Arena { room: *mut MaybeUninit<u64>, cap: usize, used: Cell<usize> }
impl Arena {
  fn new(n: usize) -> Self { Arena { room: Box::into_raw(vec![MaybeUninit::<u64>::uninit(); n].into_boxed_slice()) as *mut _, cap: n, used: Cell::new(0) } }
  fn put<T: Copy>(&self, x: T) -> *mut T { let at = self.used.get().next_multiple_of(mem::align_of::<T>()); assert!(at + mem::size_of::<T>() <= self.cap * 8); self.used.set(at + mem::size_of::<T>()); unsafe { let p = (self.room as *mut u8).add(at) as *mut T; p.write(x); p } }
}
impl Drop for Arena { fn drop(&mut self) { unsafe { drop(Box::from_raw(ptr::slice_from_raw_parts_mut(self.room, self.cap))) } } }
unsafe fn sum(mut p: *const i32, end: *const i32) -> i32 { let mut n = 0i32; while p != end { n = n.wrapping_add(*p); p = p.add(1); } n }
unsafe fn twice(p: *mut u32) { *p = (*p).wrapping_mul(2); }
struct Tree { root: *mut Leaf, len: usize }
struct Leaf { key: i32, val: String, up: *mut Leaf, kids: [*mut Leaf; 2] }
impl Tree {
  unsafe fn slot(&mut self, key: i32) -> (*mut Leaf, *mut *mut Leaf) { let (mut up, mut at) = (ptr::null_mut(), &raw mut self.root); while !(*at).is_null() && (**at).key != key { up = *at; at = &raw mut (*up).kids[(key > (*up).key) as usize]; } (up, at) }
  unsafe fn put(&mut self, key: i32, val: &str) -> Option<String> { let (up, at) = self.slot(key); if (*at).is_null() { *at = Box::into_raw(Box::new(Leaf { key, val: val.into(), up, kids: [ptr::null_mut(); 2] })); self.len += 1; None } else { Some(mem::replace(&mut (**at).val, val.into())) } }
  unsafe fn cut(&mut self, key: i32) -> Option<String> { let (up, at) = self.slot(key); let n = *at; if n.is_null() { return None } if !(*n).kids[0].is_null() && !(*n).kids[1].is_null() { let mut m = (*n).kids[1]; while !(*m).kids[0].is_null() { m = (*m).kids[0]; } let k = (*m).key; let v = self.cut(k).unwrap(); (*n).key = k; return Some(mem::replace(&mut (*n).val, v)); } let kid = if (*n).kids[0].is_null() { (*n).kids[1] } else { (*n).kids[0] }; *at = kid; if let Some(k) = kid.as_mut() { k.up = up; } self.len -= 1; Some(Box::from_raw(n).val) }
  unsafe fn next(mut n: *mut Leaf) -> *mut Leaf { if !(*n).kids[1].is_null() { n = (*n).kids[1]; while !(*n).kids[0].is_null() { n = (*n).kids[0]; } return n } while !(*n).up.is_null() && (*(*n).up).kids[1] == n { n = (*n).up; } (*n).up }
  unsafe fn all(&self) -> Vec<(i32, &str)> { let mut out = vec![]; let mut n = self.root; if n.is_null() { return out } while !(*n).kids[0].is_null() { n = (*n).kids[0]; } while !n.is_null() { out.push(((*n).key, (*n).val.as_str())); n = Tree::next(n); } out }
}
impl Drop for Tree { fn drop(&mut self) { unsafe { while !self.root.is_null() { let k = (*self.root).key; self.cut(k); } } } }
struct Ring<T, const N: usize> { room: [MaybeUninit<T>; N], head: usize, len: usize }
impl<T, const N: usize> Ring<T, N> {
  fn new() -> Self { Ring { room: [const { MaybeUninit::uninit() }; N], head: 0, len: 0 } }
  fn push(&mut self, x: T) -> Result<(), T> { if self.len == N { return Err(x) } self.room[(self.head + self.len) % N].write(x); self.len += 1; Ok(()) }
  fn pop(&mut self) -> Option<T> { if self.len == 0 { return None } let x = unsafe { self.room[self.head].assume_init_read() }; self.head = (self.head + 1) % N; self.len -= 1; Some(x) }
  fn iter(&self) -> impl Iterator<Item = &T> + '_ { (0..self.len).map(move |i| unsafe { &*self.room[(self.head + i) % N].as_ptr() }) }
}
impl<T, const N: usize> Drop for Ring<T, N> { fn drop(&mut self) { while self.pop().is_some() {} } }
union Slot<T> { val: ManuallyDrop<T>, next: usize }
struct Slab<T> { room: Vec<Slot<T>>, used: Vec<bool>, free: usize }
impl<T> Slab<T> {
  fn new() -> Self { Slab { room: vec![], used: vec![], free: usize::MAX } }
  fn add(&mut self, x: T) -> usize { let at = self.free; if at == usize::MAX { self.room.push(Slot { val: ManuallyDrop::new(x) }); self.used.push(true); return self.room.len() - 1 } unsafe { self.free = self.room[at].next; self.room[at].val = ManuallyDrop::new(x); } self.used[at] = true; at }
  fn cut(&mut self, at: usize) -> Option<T> { if !*self.used.get(at)? { return None } self.used[at] = false; unsafe { let x = ManuallyDrop::take(&mut self.room[at].val); self.room[at].next = self.free; self.free = at; Some(x) } }
  fn get(&self, at: usize) -> Option<&T> { if *self.used.get(at)? { Some(unsafe { &*self.room[at].val }) } else { None } }
}
impl<T> Drop for Slab<T> { fn drop(&mut self) { for i in 0..self.room.len() { self.cut(i); } } }
#[repr(C)] #[derive(Debug, Clone, Copy, PartialEq)] struct M { b: bool, c: char, w: u128, d: f64, n: usize, o: Option<std::num::NonZeroU16>, s: f32 }
#[repr(C, align(16))] #[derive(Debug, Clone, Copy)] struct A16 { x: u8, y: u32 }
#[repr(C, packed(2))] #[derive(Debug, Clone, Copy)] struct P2 { x: u8, y: u32, z: u64 }
fn at<T>(x: &T) -> usize { x as *const T as usize }
fn same<T>(x: &mut T) -> *mut T { x }
#[repr(C)] #[derive(Debug, PartialEq)] struct W<X: ?Sized> { a: u8, n: u32, x: X }
unsafe fn wide(a: u8, n: u32, l: &[u16]) -> *mut W<[u16]> { let p = alloc::alloc(Layout::from_size_align(8 + l.len() * 2, 4).unwrap().pad_to_align()); let q = ptr::slice_from_raw_parts_mut(p as *mut u16, l.len()) as *mut W<[u16]>; (&raw mut (*q).a).write(a); (&raw mut (*q).n).write(n); ptr::copy_nonoverlapping(l.as_ptr(), &raw mut (*q).x as *mut u16, l.len()); q }
fn total(w: &W<[u16]>) -> u32 { w.n + w.x.iter().map(|x| *x as u32).sum::<u32>() }
fn words<A: Copy, B: Copy>(l: &mut [A]) -> &mut [B] { assert!(mem::align_of::<B>() <= mem::align_of::<A>()); unsafe { slice::from_raw_parts_mut(l.as_mut_ptr() as *mut B, mem::size_of_val(l) / mem::size_of::<B>()) } }
#[repr(C)] #[derive(Debug, Clone, Copy, PartialEq)] struct H { f: F, t: [T; 2], m: [[u8; 2]; 2] }
#[repr(C)] #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)] struct B { a: u8, b: [u8; 2], c: [[u8; 2]; 1] }
trait Laid: Copy + Debug + PartialEq { fn key(&self) -> i64; fn poke(&mut self, n: u8); fn lend(&mut self) -> &mut [u8; 2]; fn seen(&self) -> &[u8]; fn both(&mut self, o: &mut Self) { let k = *o; o.poke(9); mem::swap(self, o); o.lend()[0] = k.key() as u8; } }
impl Laid for H { fn key(&self) -> i64 { self.f.z as i64 + self.t[1].0 as i64 } fn poke(&mut self, n: u8) { self.f.w[3] ^= n as u16; self.t[0] = T(self.t[1].0 / 2); self.m[1][0] = n; } fn lend(&mut self) -> &mut [u8; 2] { self.f.x ^= 1; &mut self.m[1] } fn seen(&self) -> &[u8] { &self.m[0] } }
impl Laid for B { fn key(&self) -> i64 { self.a as i64 * 2 + self.b[0] as i64 } fn poke(&mut self, n: u8) { let B { a, b, .. } = self; mem::swap(a, &mut b[1]); self.c[0][1] = n; } fn lend(&mut self) -> &mut [u8; 2] { &mut self.b } fn seen(&self) -> &[u8] { &self.b[1..] } }
unsafe extern "C" fn called(data: *mut c_void, n: i32) -> i32 { let v = &mut *(data as *mut Vec<i32>); v.push(n); v.len() as i32 }
fn call(f: unsafe extern "C" fn(*mut c_void, i32) -> i32, data: *mut c_void) -> i32 { unsafe { f(data, 1) + f(data, 2) } }
fn split<T>(x: &mut [T], at: usize) -> (&mut [T], &mut [T]) { let n = x.len(); let p = x.as_mut_ptr(); assert!(at <= n); unsafe { (slice::from_raw_parts_mut(p, at), slice::from_raw_parts_mut(p.add(at), n - at)) } }
'''

INT = {"u8": 1, "i8": 1, "u16": 2, "i16": 2, "u32": 4, "i32": 4, "u64": 8, "i64": 8}
ALIGN = {**INT, "C": 8, "F": 4, "K": 1, "T": 4, "E": 1}
SIZE = {**INT, "F": 16, "K": 15, "T": 4, "E": 1, "C": 32}
FIELDS = {
    "O": {"c": "C", "a": ("C", 2), "f": ("F", 2), "k": "K", "w": ("u32", 4), "y": ("u8", 8), "r": "R", "q": ("R", 2), "e": "E", "g": "G<u8, i64>", "l": ("i16", 6), "m": (("u16", 3), 2), "x": "X", "u": "u64"},
    "C": {"a": "u8", "b": "u32", "c": "u16", "d": ("u8", 3), "e": "i64"},
    "F": {"x": "u16", "y": "u16", "z": "i32", "w": ("u16", 4)},
    "K": {"a": "u8", "b": "u32", "c": "u16", "d": "i64"},
    "R": {"n": "i32", "s": "String", "v": "Vec<u16>", "t": "Y", "o": "Option<i32>", "f": "F", "z": "Z"},
    "G<u8, i64>": {"x": "u8", "y": "i64"},
    "X": {"0": "i32", "1": "String"},
    "Y": {"0": "u8", "1": "i64"},
}
NAMES = {"X": "(i32, String)", "Y": "(u8, i64)"}
COPY = {*INT, "C", "F", "K", "T", "E", "G<u8, i64>", "Option<i32>", "Y"}


def name(t): return f"[{name(t[0])}; {t[1]}]" if isinstance(t, tuple) else NAMES.get(t, t)
def copies(t): return copies(t[0]) if isinstance(t, tuple) else t in COPY
def size(t): return size(t[0]) * t[1] if isinstance(t, tuple) else SIZE.get(t)
def align(t): return align(t[0]) if isinstance(t, tuple) else ALIGN.get(t, 8)
def solid(t): return solid(t[0]) if isinstance(t, tuple) else t in INT or t in ("F", "K", "T")  # no padding, and any bytes will do


class Raw:
    def __init__(s, seed):
        s.r = random.Random(seed)
        s.n = 0

    def c(s, *a): return s.r.choice(a)
    def nm(s, p="v"): s.n += 1; return f"{p}{s.n}"
    def i(s, n): return s.r.randrange(n)

    # ---- places below `*p`, which is an O: an lvalue, and whether it is packed

    def wander(s, want=None, d=4):
        for _ in range(400):
            place, t, packed = "(*p)", "O", False
            for _ in range(s.r.randrange(1, d + 1)):
                if isinstance(t, tuple):
                    i = s.i(t[1])
                    q = s.c("index", "index", "add", "cast")
                    if q == "index" or packed: place += f"[{i}]"
                    elif q == "add": place = f"(*(&raw mut {place} as *mut {name(t[0])}).add({i}))"
                    else: place = f"(*addr_of_mut!({place}).cast::<{name(t[0])}>().offset({i}))"
                    t = t[0]
                elif t in FIELDS:
                    f = s.r.choice([*FIELDS[t]])
                    if t in ("C", "F", "G<u8, i64>") and s.r.random() < .2 and not packed:
                        how = s.c("as *mut u8).add", "as *mut ()).byte_add")
                        place = f"(*((&raw mut {place} {how}(offset_of!({name(t)}, {f})) as *mut {name(FIELDS[t][f])}))"
                    elif t == "C" and f == "b" and s.r.random() < .3: place = f"(*{place}.bump())"
                    else: place += "." + f
                    packed = packed or t == "K"
                    t = FIELDS[t][f]
                else: break
                if want == t and s.r.random() < .7: break
            if place != "(*p)" and (want is None or t == want): return place, t, packed
        return "(*p).c.b", "u32", False

    def ptr(s, place, t): return s.c(f"(&raw mut {place})", f"addr_of_mut!({place})", f"(&raw mut {place})", f"(&mut {place} as *mut {name(t)})")

    def lit(s, t):
        if isinstance(t, tuple): return "[" + ", ".join(s.lit(t[0]) for _ in range(t[1])) + "]"
        n = s.i(100)
        if t in INT: return s.c(f"{n}{t}", f"{n}{t}", f"{t}::MAX", f"{t}::MIN", f"-{n}{t}" if t[0] == "i" else f"!{n}{t}")
        return {"C": f"c({n})", "F": f"f({n})", "K": f"k({n})", "T": f"T({n})", "E": s.c("E::A", "E::C"), "R": f"r({n})", "String": s.c(f'"t{n}".to_string()', "String::new()", '"éa".to_string()'), "Vec<u16>": s.c("vec![]", f"vec![{n}, 1, 2]"),
                "Option<i32>": s.c("None::<i32>", f"Some({n})"), "Z": s.c("Z::N", f"Z::I({n})", f"Z::S(format!(\"z{n}\"))", f"Z::P {{ f: f({n}), k: 3 }}"), "G<u8, i64>": f"G {{ x: {n}, y: -{n} }}", "X": f'({n}, "x".to_string())', "Y": f"({n}, 5)"}[t]

    # One statement about what p leads to.
    def st(s):
        place, t, packed = s.wander()
        k = s.i(20)
        # (A `&mut` ends what other pointers to the place may do, so there is one only where the pointer is used once.)
        raw = f"(&raw mut {place})"
        q, ty = raw if 5 <= k < 8 or isinstance(t, tuple) else s.ptr(place, t), name(t)
        if packed:
            q = raw
            return s.c(f"s({{ {place} }});", f"{place} = {s.lit(t)};", f"{q}.write_unaligned({s.lit(t)});", f"s({q}.read_unaligned());", f"s(ptr::read_unaligned({q} as *const {ty}));", f"let v = {place}; s(v);",
                       f"for (i, b) in slice::from_raw_parts({q} as *const u8, {size(t)}).iter().enumerate() {{ s((i, b)); }}" if solid(t) else f"s({{ {place} }});")
        if k < 2: return f"{place} = {s.lit(t)};"
        if k < 4: return s.c(f"s(&{place});", f"s(&*{q});", f"s(&{q}.as_ref().unwrap());", f"s(&*NonNull::new({q}).unwrap().as_ptr());", f"s(NonNull::new_unchecked({q}).as_ref());")
        if k == 4: return s.c(f"s({q}.replace({s.lit(t)}));", f"s(ptr::replace({q}, {s.lit(t)}));", f"s(mem::replace(&mut {place}, {s.lit(t)}));")
        if k == 5:
            b, u, pk = s.wander(t)
            if u != t or pk or ".bump" in b + place: return f"{q}.write({s.lit(t)});" if copies(t) else f"s(&{place});"
            return s.c(f"ptr::swap({q}, {f"(&raw mut {b})"});", f"{{ let a = {q}; let b = {f"(&raw mut {b})"}; if a != b {{ mem::swap(&mut *a, &mut *b); }} else {{ s(\"same\"); }} }}", f"{q}.swap({f"(&raw mut {b})"});", f"s({q} == {f"(&raw mut {b})"});", f"s(ptr::eq({q}, {f"(&raw mut {b})"}));")
        if k < 8 and copies(t):
            b, u, pk = s.wander(t)
            b = f"(&raw mut {b})"
            if u == t and not pk and ".bump" not in b + place: return s.c(f"ptr::copy({b}, {q}, 1);", f"*{q} = *{b};", f"{q}.write({b}.read());", f"{q}.copy_from({b}, 1);", f"s(*{b} == *{q});" if t != "Y" and not isinstance(t, tuple) else f"s(*{b});")
            return s.c(f"{q}.write({s.lit(t)});", f"s({q}.read());", f"s(ptr::read({q}));", f"s(*{q});", f"let v: {ty} = {q}.read_volatile(); s(v);", f"{q}.write_volatile({s.lit(t)});", f"s(mem::transmute_copy::<{ty}, {ty}>(&*{q}));")
        if k < 14 and solid(t):
            n, j = size(t), s.i(size(t))
            if k == 8: return f"s(slice::from_raw_parts({q} as *const u8, {n}));"
            if k == 9: return f"*({q} as *mut u8).add({j}) {s.c('=', '^=', '|=', '&=')} {s.i(256)};"
            if k == 10: return f"for b in slice::from_raw_parts_mut({q}.cast::<u8>(), {n}) {{ *b = b.wrapping_add({s.i(200)}); }}"
            if k == 11: return f"let b: [u8; {n}] = mem::transmute(*{q}); s(b);" if copies(t) else f"s(&{place});"
            if k == 12: return f"({q} as *mut u8).add({j}).write_bytes({s.i(256)}, {s.r.randrange(n - j + 1)});"
            fit = [(u, z) for u, z in INT.items() if z <= align(t) and n >= z]
            u, z = s.r.choice(fit)
            i = s.i(n // z)
            return s.c(f"s(*({q} as *const {u}).add({i}));", f"*({q} as *mut {u}).add({i}) = {s.lit(u)};", f"s(({q} as *const {u}).add({i}).read());", f"s(slice::from_raw_parts({q} as *const {u}, {n // z}));", f"s(*({q} as *const [{u}; {n // z}]));")
        if isinstance(t, tuple): return s.over(q, t)
        if t == "E": return s.c(f"s(*({q} as *const u8));", f"*({q} as *mut u8) = {s.c(1, 2, 7)};", f"s(mem::transmute::<u8, E>({s.c(1, 2, 7)}));", f"s(match {place} {{ E::A => 1, E::B => 2, E::C => 3 }});", f"s({place} as u8);")
        if t in ("String", "Vec<u16>", "R", "X", "Z"):
            v = s.nm()
            return s.c(f"let {v} = {q}.read(); s(&{v}); {q}.write({v});", f"ptr::drop_in_place({q}); {q}.write({s.lit(t)});", f"drop({q}.replace({s.lit(t)}));", f"let {v} = ManuallyDrop::new(ptr::read({q})); s(&*{v});",
                       {"String": f"(*{q}).push('é');", "Vec<u16>": f"(*{q}).push({s.i(9)});", "R": f"(*{q}).n += 1;", "X": f"{place}.1.push('x');", "Z": f"if let Z::I(n) = &mut *{q} {{ let n: *mut i32 = n; *n += 1; }}"}[t],
                       {"String": f"for b in (*{q}).as_bytes_mut() {{ if b.is_ascii_lowercase() {{ *b -= 32; }} }}", "Vec<u16>": f"s(mem::take(&mut *{q}));", "R": f"let R {{ n: a, s: b, .. }} = &mut *{q}; b.push('!'); *a = b.len() as i32;", "X": f"let (a, b) = &mut *{q}; *a = b.len() as i32;",
                        "Z": f"match &mut *{q} {{ Z::P {{ f, .. }} => {{ let x = &raw mut f.w; (*x)[1] = 9; }} o => *o = Z::P {{ f: f(8), k: 1 }} }}"}[t])
        if t in INT:
            other = s.r.choice([u for u, z in INT.items() if z == INT[t]])
            return s.c(f"{place} = {place}.wrapping_add({s.i(99)});", f"*({q} as *mut {other}) = ({q} as *const {other}).read().wrapping_mul(3);", f"s({place});", f"twice({q});" if t == "u32" else f"s(*{q} as i64);", f"s(mem::transmute::<{t}, {other}>({place}));",
                       f"s((&*({q} as *const Cell<{t}>)).replace({s.lit(t)}));", f"*{q} ^= {s.i(100)};")
        if t in ("C", "F"): return s.c(f"s({place}.sum());" if t == "C" else f"s({place}.up());", f"s({q}.read());", f"let v = *{q}; s(v);", f"*{place}.bump() += 1;" if t == "C" else f"{{ let d: *mut dyn Tr = {q}; s((*d).up()); s((*d).go()); }}", f"{q}.write({s.lit(t)});")
        return f"s(&{place});"

    # q points to an array.
    def over(s, q, t):
        item, n = t
        ty = name(item)
        a, b, m = s.i(n), s.i(n), s.r.randrange(1, n + 1)
        m2 = min(m, n - a, n - b)
        e = f"({q} as *mut {ty})"
        out = [f"ptr::swap({e}.add({a}), {e}.add({b}));", f"for i in 0..{n} {{ s(&*{e}.add(i)); }}", f"s(slice::from_raw_parts({e}, {m}));", f"s(&*ptr::slice_from_raw_parts({e}.add({a}), {n - a}));", f"slice::from_raw_parts_mut({e}, {n}).reverse();",
               f"slice::from_raw_parts_mut({e}, {n}).swap({a}, {b});", f"{{ let (x, y) = split(&mut *{q}, {a}); s(x); y.reverse(); }}", f"s({e}.add({a}).offset_from({e}.add({b})));", f"{{ let mut i = {e}; let end = i.add({n}); while i < end {{ s(&*i); i = i.add({s.c(1, n)}); }} }}",
               f"s((&*{q}).get_unchecked({a}));", f"{{ let x = {e}.add({a}).read(); {e}.add({a}).write(x); }}", f"{{ let r = (*{q}).as_mut_ptr_range(); let mut i = r.end; while i > r.start {{ i = i.sub(1); s(&*i); }} }}"]
        if copies(t):
            out += [f"ptr::copy({e}.add({a}), {e}.add({b}), {m2});", f"{e}.add({b}).copy_from({e}.add({a}), {m2});", f"*{e}.add({a}) = {s.lit(item)};", f"let v = *{q}; s(v);", f"let v: Vec<{ty}> = slice::from_raw_parts({e}, {n}).to_vec(); s(v);",
                    f"{e}.add({a}).write({s.lit(item)});", f"{e}.add({a}).copy_to({e}.add({b}), {m2});"]
            if n >= 2: out += [f"ptr::copy_nonoverlapping({e}, {e}.add({n - n // 2}), {n // 2});", f"ptr::swap_nonoverlapping({e}, {e}.add({n - n // 2}), {n // 2});"]
            if n % 2 == 0: out += [f"s(*({q} as *const [[{ty}; {n // 2}]; 2]));", f"s(({q} as *mut [{ty}; 2]).add({s.i(n // 2)}).read());", f"s(mem::transmute::<{name(t)}, [[{ty}; 2]; {n // 2}]>(*{q}));"]
        return s.r.choice(out)

    def struct(s):
        make, end = s.c(("let mut x = new(); let p = &raw mut x;", "s(&*p);"), ("let p = Box::into_raw(Box::new(new()));", "s(&*p); drop(Box::from_raw(p));"), ("let l = Layout::new::<O>(); let p = alloc::alloc(l) as *mut O; p.write(new());", "s(p.read()); alloc::dealloc(p.cast(), l);"),
                        ("let mut l = vec![new(), new()]; let p = l.as_mut_ptr().add(1);", "s(&*p); s(&(*p.sub(1)).c);"), ("let mut x = MaybeUninit::<O>::uninit(); x.write(new()); let p = x.as_mut_ptr();", "s(x.assume_init());"),
                        ("let p: *mut O = Box::leak(Box::new(new()));", "s(*Box::from_raw(p));"), ("let mut x = ManuallyDrop::new(new()); let p: *mut O = &mut *x;", "s(&*p); ptr::drop_in_place(p);"),
                        ("let x = UnsafeCell::new(new()); let p = x.get();", "s(x.into_inner());"), ("let p = Rc::into_raw(Rc::new(new())).cast_mut();", "let x = Rc::from_raw(p); s(Rc::strong_count(&x)); s(&x);"),
                        ("let mut x = [new(), new()]; let p = x.as_mut_ptr();", "s(&*p.add(1)); s(&*p);"))
        return f"{make} {' '.join(s.st() for _ in range(s.r.randrange(2, 7)))} {end}"

    # ---- other things, each with its own data

    def numbers(s):
        t = s.r.choice([*INT])
        n = s.r.randrange(2, 9)
        lits = ", ".join(s.lit(t) for _ in range(n))
        make, end = s.c((f"let mut l: [{t}; {n}] = [{lits}]; let p = l.as_mut_ptr();", "s(l);"), (f"let mut l: Vec<{t}> = vec![{lits}]; let p = l.as_mut_ptr();", "s(l);"), (f"let mut l: Box<[{t}]> = Box::new([{lits}]); let p = l.as_mut_ptr();", "s(l);"),
                        (f"let p = Box::into_raw(vec![{lits}].into_boxed_slice()) as *mut {t};", f"s(Box::from_raw(ptr::slice_from_raw_parts_mut(p, {n})));"), (f"let mut l = ManuallyDrop::new(vec![{lits}]); let p: *mut {t} = l.as_mut_ptr();", f"s(Vec::from_raw_parts(p, {n}, l.capacity()));"),
                        (f"let p = alloc::alloc_zeroed(Layout::array::<{t}>({n}).unwrap()) as *mut {t};", f"s(slice::from_raw_parts(p, {n})); alloc::dealloc(p as *mut u8, Layout::array::<{t}>({n}).unwrap());"))
        out = []
        for _ in range(s.r.randrange(2, 6)):
            out.append(s.over("(p as *mut [{}; {}])".format(t, n), (t, n)) if s.r.random() < .6 else s.bytes(t, n))
        return f"{make} {' '.join(out)} {end}"

    def bytes(s, t, n):
        z = INT[t]
        whole = n * z
        a = s.i(whole)
        u, w = s.r.choice([(u, w) for u, w in INT.items() if w <= whole])
        at = s.r.randrange(whole - w + 1)
        return s.c(f"s(*(p as *const u8).add({a}));", f"*(p as *mut u8).add({a}) = {s.i(256)};", f"s(slice::from_raw_parts(p as *const u8, {whole}));", f"s((p as *const u8).add({at}).cast::<{u}>().read_unaligned());", f"p.byte_add({at}).cast::<{u}>().write_unaligned({s.lit(u)});",
                   f"slice::from_raw_parts_mut(p as *mut u8, {whole}).rotate_left({a});", f"(p as *mut u8).add({a}).write_bytes({s.i(256)}, {s.r.randrange(whole - a + 1)});", f"ptr::copy((p as *const u8).add({a}), p as *mut u8, {whole - a});",
                   f"for i in (0..{whole}).step_by({w}) {{ if i + {w} <= {whole} {{ s(ptr::read_unaligned((p as *const u8).add(i) as *const {u})); }} }}", f"s({{ let (a, b, c) = slice::from_raw_parts(p, {n}).align_to::<u8>(); (a.len(), b.len(), c.len()) }});",
                   f"s(*(p.wrapping_add({n + 3}).wrapping_sub({n + 3 - s.i(n)})));")

    def union(s):
        fs = {"w": "u32", "i": "i32", "f": "f32", "h": "[u16; 2]", "b": "[u8; 4]", "t": "T"}
        def v(f): return s.lit("u32").replace("!", "!") if f == "w" else s.lit("i32") if f == "i" else s.c("1.5", "-0.0", "f32::INFINITY") if f == "f" else f"[{s.i(999)}, {s.i(999)}]" if f == "h" else f"[{s.i(9)}, 0, {s.i(256)}, {s.i(128)}]" if f == "b" else f"T({s.i(9999)})"
        f = s.r.choice([*fs])
        out = [s.c(f"let mut x = U {{ {f}: {v(f)} }}; let p = &raw mut x;", f"let p = Box::leak(Box::new(U {{ {f}: {v(f)} }})) as *mut U;", f"let mut l = [U {{ w: 1 }}, U {{ {f}: {v(f)} }}]; let p = l.as_mut_ptr().add(1);")]
        for _ in range(s.r.randrange(3, 8)):
            f, g = s.r.choice([*fs]), s.r.choice([*fs])
            j = s.i(2)
            shows = lambda f: "s((*p).f.to_bits());" if f == "f" else f"s((*p).{f});"
            out.append(s.c(shows(f), shows(f), f"(*p).{f} = {v(f)};", f"(*p).h[{j}] = {s.i(9999)};", f"(*p).b[{s.i(4)}] ^= {s.i(256)};", f"(*p).t.0 = (*p).t.0.wrapping_add(1);", f"*p = U {{ {g}: {v(g)} }};", f"let y = *p; s(y.w);", f"s(*(p as *const u32));", f"*(p as *mut [u8; 4]) = [{s.i(9)}, 2, 3, 4];",
                           "match *p { U { b: [1, ..] } => s(1), U { w } => s(w) }", f"{{ let U {{ h: [a, b] }} = &mut *p; mem::swap(a, b); }}", f"s(mem::transmute::<U, i32>(*p));", f"{{ let h = &raw mut (*p).h; (*h)[{j}] += 1 * ((*h)[{j}] < 9) as u16; }}", "s(mem::size_of_val(&*p));"))
        return " ".join(out)

    def owners(s):
        return s.c(
            f"let mut x = V {{ s: ManuallyDrop::new({s.lit('String')}) }}; (*x.s).push('u'); s(&*x.s); ManuallyDrop::drop(&mut x.s); x.l = ManuallyDrop::new(vec![1, {s.i(9)}]); (*x.l).push(3); s(ManuallyDrop::take(&mut x.l)); x.n = {s.i(99)}; s(x.n);",
            f"let mut x = ManuallyDrop::new(D({s.i(99)})); x.0 += 1; s(&*x); {s.c('ManuallyDrop::drop(&mut x);', 'drop(ManuallyDrop::into_inner(x));', 'drop(ManuallyDrop::take(&mut x));', 'drop(ptr::read(&*x));', '')} s(1);",
            f"let x = D({s.i(99)}); let y = ptr::read(&x); mem::forget({s.c('x', 'y')}); s(2);",
            f"let mut l = vec![D(1), D(2), D(3), D(4)]; let n = l.len(); l.set_len(0); let p = l.as_mut_ptr(); for i in {s.c('0..n', '(0..n).rev()')} {{ {s.c('drop(p.add(i).read());', 'ptr::drop_in_place(p.add(i));', 'let d = ptr::read(p.add(i)); s(d.0);')} }} s(l.len()); l.push(D(5));",
            f"let mut l = vec![D(1), D(2), D(3)]; let p = l.as_mut_ptr(); let x = ptr::replace(p.add({s.i(3)}), D({s.i(99)})); s(&x); ptr::swap(p, p.add({s.i(3)})); s(&l);",
            f"let mut l = vec![{s.i(9)}, 2, 3, 4]; l.reserve(4); let p = l.as_mut_ptr(); for i in 0..{s.r.randrange(1, 5)} {{ p.add(4 + i).write(i as i32 * 10); l.set_len(5 + i); }} s(&l); l.set_len(2); s(l);",
            f"let p = Box::into_raw(Box::new(D({s.i(99)}))); (*p).0 *= 2; s(&*p); let b = Box::from_raw(p); s(b.go());",
            f"let b: Box<dyn Tr> = {s.c('Box::new(D(3))', 'Box::new(4)', 'Box::new(f(5))')}; let p = Box::into_raw(b); s((*p).go()); s((*p).up()); s((*p).go()); drop(Box::from_raw(p));",
            f"let l: Vec<*mut dyn Tr> = vec![Box::into_raw(Box::new(D(1))), Box::into_raw(Box::new({s.i(9)})), Box::into_raw(Box::new(f(7)))]; for &p in &l {{ s((*p).up()); }} for p in l {{ s((*p).go()); drop(Box::from_raw(p)); }}",
            f"let a = Rc::new(D({s.i(99)})); let p = Rc::into_raw(a.clone()); s((*p).0); Rc::increment_strong_count(p); s(Rc::strong_count(&a)); let b = Rc::from_raw(p); s(Rc::ptr_eq(&a, &b)); drop(a); {s.c('Rc::decrement_strong_count(p);', 'drop(Rc::from_raw(p));')} s(Rc::strong_count(&b));",
            f"let a = Arc::new({s.lit('u32')}); let p = Arc::into_raw(a); s(*p); let a = Arc::from_raw(p); s(Arc::as_ptr(&a) == p); s(a);",
            f"let o: Option<Box<i32>> = {s.c('None', 'Some(Box::new(5))')}; let p: *mut i32 = mem::transmute(o); s(p.is_null()); let o: Option<Box<i32>> = mem::transmute(p); s(o);",
            f"let x = 5; let o: Option<&i32> = {s.c('None', 'Some(&x)')}; let p: *const i32 = mem::transmute(o); s(p.is_null()); s(p.as_ref()); s(p.as_ref().copied().map_or(0, |n| n + 1)); s(ptr::null::<u8>().is_null());")

    def uninit(s):
        n = s.r.randrange(2, 6)
        t = s.c("i32", "u8", "D", "String", "C", "u64")
        v = lambda i: f"D({i} as i32)" if t == "D" else f"format!(\"m{{}}\", {i})" if t == "String" else f"c({i} as u8)" if t == "C" else f"{i} as {t} * 3"
        end = s.c(f"let x: [{t}; {n}] = mem::transmute(a); s(x);", f"for x in a {{ s(x.assume_init()); }}", f"for x in &a {{ s(x.assume_init_ref()); }} for x in &mut a {{ x.assume_init_drop(); }}", f"let x = (&raw const a as *const [{t}; {n}]).read(); s(&x);", f"for x in &a {{ s(x.assume_init_read()); }}",
                  f"s(&*(&raw const a as *const [{t}; {n}])); let p = a.as_mut_ptr() as *mut {t}; for i in 0..{n} {{ ptr::drop_in_place(p.add(i)); }}", f"s(slice::from_raw_parts(a.as_ptr() as *const {t}, {n})); ptr::drop_in_place(&raw mut a as *mut [{t}; {n}]);")
        fill = s.c(f"for (i, x) in a.iter_mut().enumerate() {{ x.write({v('i')}); }}", f"for i in (0..{n}).rev() {{ a[i] = MaybeUninit::new({v('i')}); }}", f"let p = a.as_mut_ptr() as *mut {t}; for i in 0..{n} {{ p.add(i).write({v('i')}); }}", f"for i in 0..{n} {{ a[i].as_mut_ptr().write({v('i')}); }}")
        one = s.c(f"let mut x = MaybeUninit::<{t}>::uninit(); let y = x.write({v(4)}); s(&*y); let mut x = x.assume_init(); s(x);",
                  f"let mut x = MaybeUninit::<C>::uninit(); let p = x.as_mut_ptr(); (&raw mut (*p).a).write(1); (&raw mut (*p).b).write({s.i(99)}); addr_of_mut!((*p).c).write(3); (*p).d = [4, 5, 6]; (*p).e = -7; s(x.assume_init());",
                  f"let mut x = MaybeUninit::<R>::uninit(); let p = x.as_mut_ptr(); (&raw mut (*p).n).write(1); (&raw mut (*p).s).write({s.lit('String')}); (&raw mut (*p).v).write(vec![2]); (&raw mut (*p).t).write((3, 4)); (&raw mut (*p).o).write(None); (&raw mut (*p).f).write(f(5)); (&raw mut (*p).z).write({s.lit('Z')}); (&raw mut (*p).b).write(Box::new(6)); let x = x.assume_init(); s(&x);",
                  f"let x: {s.c('F', '[u16; 3]', '(u8, i64)', 'Option<Box<i32>>', '[F; 2]', 'u64')} = {s.c('mem::zeroed()', 'MaybeUninit::zeroed().assume_init()')}; s(x);")
        return s.c(f"let mut a: [MaybeUninit<{t}>; {n}] = {s.c('[const { MaybeUninit::uninit() }; ' + str(n) + ']', 'MaybeUninit::uninit().assume_init()')}; {fill} {end}", one)

    def transmutes(s):
        a, b, d, e = (s.i(256) for _ in range(4))
        return s.c(f"s(mem::transmute::<[u8; 4], u32>([{a}, {b}, {d}, {e}]));", f"s(mem::transmute::<u32, [u8; 4]>({s.lit('u32')}));", f"s(mem::transmute::<f32, u32>({a}.25)); s(mem::transmute::<u32, f32>(0x3f800000 + {a}));", f"s(mem::transmute::<[u16; 4], [u8; 8]>([{a}, {b * 7}, 3, 4]));",
                   f"s(mem::transmute::<F, [u16; 8]>(f({a})));", f"s(mem::transmute::<[u8; 16], F>([{a}; 16]));", f"s(mem::transmute::<[u8; 15], K>([{a}, {b}, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, {d}]));", f"s(mem::transmute::<K, [u8; 15]>(k({s.i(200)})));", f"s(mem::transmute::<[T; 2], u64>([T({a}), T({b})]));",
                   f"s(mem::transmute::<&str, &[u8]>({s.c(chr(34) + 'hé' + chr(34), chr(34) + 'abc' + chr(34))}));", f"s(*mem::transmute::<&u32, &T>(&{a}));", f"s(mem::transmute::<[C; 1], C>([c({s.i(200)})]).e);", f"s(mem::transmute::<i64, [i16; 4]>({s.lit('i64')}));", f"s(mem::transmute::<[bool; 2], u16>([{s.c('true', 'false')}, true]));",
                   f"s(mem::transmute::<char, u32>('é')); s(mem::transmute::<u32, char>({97 + a % 26}));", f"{{ let g: fn(u16) -> F = f; let h: fn(u16) -> F = mem::transmute(g as *const ()); s(h({a})); }}", f"s(mem::transmute::<E, u8>(E::C)); s(mem::transmute::<[u8; 3], [E; 3]>([1, 7, 2]));", f"s(mem::transmute::<u64, G<u32, u32>>(0).x);",
                   f"s(mem::transmute::<Option<std::num::NonZeroU8>, u8>(std::num::NonZeroU8::new({s.c(0, a)}))); s(mem::transmute::<u8, Option<std::num::NonZeroU8>>({s.c(0, a)}));", f"s(mem::transmute::<Vec<u32>, Vec<T>>(vec![{a}, 2]));", f"s(mem::transmute::<Box<u32>, Box<T>>(Box::new({a})));", f"s(std::str::from_utf8_unchecked(slice::from_raw_parts([{65 + a % 26}u8, 66].as_ptr(), 2)));")

    def list(s):
        t = s.c("i32", "String", "D", "F")
        v = lambda: f"D({s.i(99)})" if t == "D" else f"f({s.i(99)})" if t == "F" else s.lit(t)
        if s.r.random() < .5:
            out = [f"let mut l = List::<{t}>::new();"]
            n = 0
            for _ in range(s.r.randrange(4, 11)):
                k = s.i(10) if n else s.i(2)
                if k < 4: n += 1; out.append(f"l.push_{s.c('back', 'front')}({v()});")
                elif k == 4: n -= 1; out.append(f"s(l.pop_{s.c('back', 'front')}());")
                elif k == 5: n -= 1; out.append(f"{{ let n = l.at({s.i(n + 1)}); s(l.unlink(n)); }}")
                elif k == 6: out.append("l.reverse();")
                elif k == 7: out.append(f"{{ let n = l.at({s.i(n)}); {s.c('s(&(*n).v);', f'(*n).v = {v()};', 's(mem::replace(&mut (*n).v, ' + v() + '));', 's((*n).next.is_null());', 's((*n).prev == l.head);', 's(n == l.tail);')} }}")
                elif k == 8: out.append(f"{{ let (a, b) = (l.at({s.i(n)}), l.at({s.i(n)})); ptr::swap(&raw mut (*a).v, &raw mut (*b).v); }}")
                else: out.append("s(l.iter().collect::<Vec<_>>());")
            return " ".join(out) + " s(l.len); s(l.iter().count()); for x in l.iter() { s(x); }"
        out, n = [f"let mut l = Buf::<{t}>::new();"], 0
        for _ in range(s.r.randrange(4, 12)):
            k = s.i(10) if n else s.i(2)
            if k < 3: n += 1; out.append(f"l.push({v()});")
            elif k == 3: n += 1; out.append(f"l.insert({s.i(n)}, {v()});")
            elif k == 4: n -= 1; out.append("s(l.pop());")
            elif k == 5: n -= 1; out.append(f"s(l.remove({s.i(n + 1)}));")
            elif k == 6: out.append(f"l.swap({s.i(n)}, {s.i(n)});")
            elif k == 7: out.append(f"l[{s.i(n)}] = {v()};")
            elif k == 8: out.append("l.reverse();")
            else: out.append("s(&*l);")
        return " ".join(out) + " s((l.len, l.cap)); s(l.iter().collect::<Vec<_>>());"

    def arena(s):
        out, ps = [f"let a = Arena::new({s.r.randrange(24, 40)});"], []
        for _ in range(s.r.randrange(2, 8)):
            t = s.c("u8", "i32", "u16", "C", "F", "K", "i64", "Option<i32>", "Y")
            p = s.nm("p")
            ps.append((p, t))
            out.append(f"let {p} = a.put::<{name(t)}>({s.lit(t)});")
            if s.r.random() < .6:
                q, u = s.r.choice(ps)
                out.append(f"*{q} = {s.lit(u)};" if s.r.random() < .6 else f"s(*{q});")
        s.r.shuffle(ps)
        return " ".join(out + [f"s(*{p});" for p, _ in ps] + ["s(a.used.get());"])

    def tree(s):
        out = ["let mut t = Tree { root: ptr::null_mut(), len: 0 };"]
        for _ in range(s.r.randrange(4, 14)):
            k = s.i(10)
            out.append(s.c(f"s(t.put({k}, \"v{s.i(99)}\"));", f"t.put({k}, \"w\");", f"t.put({k}, \"x{k}\");", f"s(t.cut({k}));", "s(t.all());", f"{{ let (_, at) = t.slot({k}); if let Some(n) = (*at).as_mut() {{ n.val.push('!'); s(&n.val); s(n.up.is_null()); }} }}"))
        return " ".join(out) + " s(t.len); s(t.all());"

    def ring(s):
        t = s.c("i32", "String", "D", "u8")
        v = lambda: f"D({s.i(99)})" if t == "D" else s.lit(t)
        if s.r.random() < .5:
            out = [f"let mut q = Ring::<{t}, {s.r.randrange(1, 5)}>::new();"]
            for _ in range(s.r.randrange(4, 12)): out.append(s.c(f"s(q.push({v()}));", f"q.push({v()});", "s(q.pop());", "s(q.iter().collect::<Vec<_>>());"))
            return " ".join(out) + " s(q.len);"
        out = [f"let mut q = Slab::<{t}>::new();"]
        for _ in range(s.r.randrange(4, 12)): out.append(s.c(f"s(q.add({v()}));", f"q.add({v()});", f"s(q.cut({s.i(4)}));", f"s(q.get({s.i(4)}));"))
        return " ".join(out) + " s(q.used.len());"

    # Where things are: only whether that is the same place, or in which order.
    def where(s):
        n, i, j = s.r.randrange(3, 6), s.i(3), s.i(3)
        t = s.c("i32", "u8", "String", "F", "E", "Option<i32>", "R")
        l = ", ".join(s.lit(t) for _ in range(n))
        kind = s.c(f"vec![{l}]", f"[{l}]", f"Box::new([{l}])")
        k = s.i(12)
        if k == 0: return f"let mut l = {kind}; let (a, b) = (at(&l[{i}]), at(&l[{j}])); s(a == at(&l[{i}])); s(a.cmp(&b)); l.swap({i}, {j}); s((at(&l[{i}]) == a, at(&l[{j}]) == b)); s((a as i64 - b as i64) / mem::size_of::<{name(t)}>() as i64); s(&l[{i}]);"
        if k == 1: return f"let mut x = {s.lit(t)}; let p = same(&mut x); let q = same(&mut x); s(p == q); *q = {s.lit(t)}; s(&*q); s(at(&x) == q as usize);"
        if k == 2: return f"let l = {kind}; let ps: Vec<*const {name(t)}> = l.iter().map(|x| x as *const _).collect(); s(ps.windows(2).all(|w| w[0] < w[1])); s(ps.iter().position(|p| ptr::eq(*p, &l[{i}]))); s(ps[{i}].as_ref()); let set: BTreeSet<_> = ps.iter().rev().collect(); s(set.first() == Some(&&ps[0]));"
        if k == 3: return f"let b = Box::new({s.lit(t)}); let p = &raw const *b; let l = vec![b]; s(ptr::eq(p, &*l[0])); let o = Some(l); s(ptr::eq(p, &*o.as_ref().unwrap()[0])); s(o);"
        if k == 4: return f"let mut l = {kind}; let p = l.as_mut_ptr(); let q = ((p as usize) + {i} * mem::size_of::<{name(t)}>()) as *mut {name(t)}; s(&*q); *q = {s.lit(t)}; s(&*p.add({i})); s(q == p.add({i}));"
        if k == 5: return f"let mut l = {kind}; let g = l.as_ptr_range(); s(g.contains(&(&raw const l[{i}]))); s(g.contains(&g.end)); let (a, b) = l.split_at_mut({i}); s(a.as_ptr().add(a.len()) == b.as_ptr()); s(b[0] == a[..].first().cloned().unwrap_or({s.lit(t)}));"
        if k == 6: return f"let mut m: HashMap<*const {name(t)}, usize> = HashMap::new(); let l = {kind}; for (i, x) in l.iter().enumerate() {{ m.insert(x, i); }} s(m.len()); s(m[&(&raw const l[{i}])]); s(m.get(&ptr::null()));"
        if k == 7: return f"let a = Rc::new({s.lit(t)}); let b = a.clone(); let c = Rc::new((*a).clone()); s((Rc::ptr_eq(&a, &b), Rc::ptr_eq(&a, &c), Rc::as_ptr(&a) == &*b, ptr::eq(&*a, &*c))); let w = Rc::downgrade(&a); s(w.as_ptr() == Rc::as_ptr(&a)); let p = w.into_raw(); s(&*p); let w = Weak::from_raw(p); drop((a, b)); s(w.upgrade());"
        if k == 8: return f"let mut x = {s.lit(t)}; let mut y = {s.lit(t)}; let (a, b) = (&raw mut x, &raw mut y); let mut l = [a, b]; l.reverse(); s(l[0] == b); ptr::swap(l[0], l[1]); s(&*a); let pp = &raw mut l[{s.i(2)}]; s(&**pp); *pp = a; s(l.iter().filter(|p| **p == a).count());"
        if k == 9: return f"let x = {s.lit(t)}; let d: &dyn Debug = &x; s((d as *const dyn Debug).cast::<{name(t)}>() == &raw const x); s(mem::size_of_val(d) == mem::size_of::<{name(t)}>()); s(ptr::addr_eq(d, &x)); s(&*(d as *const dyn Debug)); let y = {s.lit(t)}; s(ptr::eq(&x, &y));"
        if k == 10: return f"let p = AtomicPtr::new(Box::into_raw(Box::new({s.lit(t)}))); let old = p.swap(Box::into_raw(Box::new({s.lit(t)})), SeqCst); s(&*old); s(p.compare_exchange(old, ptr::null_mut(), SeqCst, SeqCst).is_err()); drop(Box::from_raw(old)); let q = p.load(SeqCst); s(&*q); drop(Box::from_raw(q));"
        return f"let mut l: Vec<{name(t)}> = Vec::with_capacity(8); let p = l.as_ptr(); for x in [{l}] {{ l.push(x); }} s(p == l.as_ptr()); s(&*p.add({i})); let x = l.remove({i}); s(p == l.as_ptr()); s(at(&l[0]) == p as usize); s(x); l.clear(); s(p == l.as_ptr()); let o = mem::take(&mut l); s(o.as_ptr() == p); s(l.as_ptr() == p);"

    def mixed(s):
        n = s.i(99)
        m = f"M {{ b: {s.c('true', 'false')}, c: {s.c(chr(39) + 'x' + chr(39), chr(39) + 'é' + chr(39))}, w: {s.c('u128::MAX', str(n), '1 << 100')}, d: {s.c('1.5', '-0.0', '1e300')}, n: {n}, o: std::num::NonZeroU16::new({s.c(0, n + 1)}), s: {s.c('0.1', '-3.5')} }}"
        return s.c(
            f"let mut x = {m}; let p = &raw mut x; {' '.join(s.c('s((*p).b);', '*(&raw mut (*p).b as *mut u8) ^= 1;', 's(*(&raw const (*p).c as *const u32));', '*(&raw mut (*p).c as *mut u32) += 1;', 's(*(&raw const (*p).w as *const [u64; 2]));', '(&raw mut (*p).w).cast::<u8>().add(3).write(7);', 's((&raw const (*p).d).cast::<u64>().read());', '*(&raw mut (*p).d as *mut u64) ^= 1 << 63;', 's(*(&raw const (*p).o as *const u16));', '*(&raw mut (*p).o as *mut u16) = ' + str(s.c(0, 5)) + ';', '(*p).n = (*p).n.wrapping_sub(100);', 's((*p).s.to_bits());', '*(&raw mut (*p).s as *mut [u8; 4]) = [0, 0, 128, 63];', 'let y = p.read(); s(y == *p);') for _ in range(5))} s(*p);",
            f"let mut x = [A16 {{ x: 1, y: {n} }}, A16 {{ x: 2, y: 3 }}]; let p = &raw mut x as *mut A16; s(p.is_aligned()); s((p.add(1) as usize - p as usize, mem::size_of_val(&x), mem::align_of::<A16>())); s(*(p as *const u8).add({s.c(0, 16)})); *(p as *mut u32).add({s.c(1, 5)}) = 77; s(x);",
            f"let mut x = P2 {{ x: 1, y: {n}, z: 2 }}; let p = &raw mut x; s((offset_of!(P2, y), offset_of!(P2, z), mem::size_of::<P2>())); (&raw mut (*p).z).write_unaligned(u64::MAX - {n}); s((p as *const u8).add(2).cast::<u32>().read_unaligned()); s((p as *const [u16; 7]).cast::<u16>().add({s.r.randrange(1, 7)}).read()); s(x);",
            f"let mut v = vec![{n}]; let d = &raw mut v as *mut c_void; s(call(called, d)); s(called(d, 5)); s(&*(d as *const Vec<i32>)); s(v);",
            f"let c = Cell::new({n}); let p = c.as_ptr(); *p += 1; s(c.get()); c.set(3); s(*p); let r = RefCell::new({s.lit('String')}); (*r.as_ptr()).push('x'); s(r.borrow().len()); s(&r); let u = UnsafeCell::new([1, 2, 3]); (*u.get())[{s.i(3)}] = {n}; s(u.into_inner());",
            f"let mut x = {s.lit('u32')}; let p = &raw mut x; let a = AtomicU32::from_ptr(p); a.fetch_add(3, SeqCst); a.fetch_xor({n}, SeqCst); s(a.load(SeqCst)); s(*p); let a = AtomicU32::new({n}); *a.as_ptr() += 1; s(a.swap(5, SeqCst)); s(a);",
            f"let mut t = {s.lit('String')} + \"héllo\"; let mut t = ManuallyDrop::new(t); let (n, c) = (t.len(), t.capacity()); let p = t.as_mut_vec().as_mut_ptr(); let t = String::from_raw_parts(p, n, c); s(std::str::from_utf8(slice::from_raw_parts(t.as_ptr(), n)).unwrap()); s(&t); let b = t.into_boxed_str(); let r: *mut str = Box::into_raw(b); s((*r).len()); (*r).make_ascii_uppercase(); s(&*r); drop(Box::from_raw(r));",
            f"let l: Box<[{s.c('String', 'D')}]> = Vec::new().into_boxed_slice(); s(l.len()); let l: Box<[D]> = vec![D({n}), D(2)].into_boxed_slice(); let p = Box::into_raw(l); s((*p).len()); (&mut (*p))[1].0 += 1; let l = Box::from_raw(p); s(l.into_vec());",
            f"let mut l = vec![{s.lit('i32')}, 2, 3]; let r = &mut l[..]; let p = r as *mut [i32]; s(p.len()); (&mut (*p))[1] = {n}; s((p as *mut i32).add(2).read()); let q = ptr::slice_from_raw_parts_mut((p as *mut i32).add(1), 2); (*q).reverse(); s(&*q); s(sum(p as *const i32, (p as *const i32).add(3))); s(l);",
            f"let a: [MaybeUninit<u8>; 8] = [MaybeUninit::uninit(); 8]; let mut b = a; let p = b.as_mut_ptr() as *mut u8; (p as *mut u16).write_unaligned(0x0201); p.add(2).cast::<u32>().write_unaligned({s.lit('u32')}); s(slice::from_raw_parts(p, 6)); s(b[1].assume_init());")

    # Structs that end in a slice or a trait object, and slices of one number as slices of another.
    def tails(s):
        n = s.r.randrange(1, 6)
        l = ", ".join(str(s.i(999)) for _ in range(n))
        k = s.i(4)
        if k < 2:
            make, end = s.c((f"let p = wide({s.i(9)}, {s.i(99)}, &[{l}]);", "let b = Box::from_raw(p); s(total(&b)); s(&b);"), (f"let mut w = W {{ a: {s.i(9)}, n: {s.i(99)}, x: [{l}] }}; let p: *mut W<[u16]> = &raw mut w;", "s(&w); s(w.x.len());"),
                            (f"let b: Box<W<[u16]>> = Box::new(W {{ a: 1, n: 2, x: [{l}] }}); let p = Box::into_raw(b);", "drop(Box::from_raw(p));"))
            out = [s.c(f"(*p).n += {s.i(9)};", f"(*p).x[{s.i(n)}] = {s.i(99)};", "s((*p).n);", "s(&(*p).x);", "s(total(&*p));", "s(mem::size_of_val(&*p));", "(*p).x.reverse();", f"(&raw mut (*p).a).write({s.i(9)});", f"(&raw mut (*p).x as *mut u16).add({s.i(n)}).write({s.i(99)});",
                       "{ let r = &mut *p; r.a = 7; r.n += r.x.len() as u32; }", "s((&raw const (*p).n).read());", f"(&raw mut (*p).n).cast::<u8>().add({s.i(4)}).write({s.i(200)});", "s((&raw const (*p).x).len());", f"if let [.., x] = &mut (*p).x {{ *x += 1; }}") for _ in range(s.r.randrange(2, 7))]
            return f"{make} {' '.join(out)} s(&*p); {end}"
        if k == 2:
            v = s.c("D(3)", "5", "f(6)")
            return f"let mut w = W {{ a: 1, n: 2, x: {v} }}; {{ let p: *mut W<dyn Tr> = &mut w; (*p).n += 5; s((*p).x.up()); s((*p).x.go()); s((*p).n); s(mem::size_of_val(&*p)); }} s(&w); let b: Box<W<dyn Tr>> = Box::new(w); s(b.x.go()); let p = Box::into_raw(b); (*p).a = 9; s((*p).x.up()); let b = Box::from_raw(p); s((b.a, b.n, b.x.go()));"
        a, b = s.c(("u32", "u8"), ("u32", "u16"), ("u64", "u32"), ("u64", "u8"), ("u16", "u8"), ("u32", "[u8; 4]"), ("u32", "[u16; 2]"), ("f32", "u32"), ("T", "u32"), ("u64", "[u32; 2]"))
        z = {"u8": 1, "u16": 2, "u32": 4, "f32": 4, "T": 4, "u64": 8, "[u8; 4]": 4, "[u16; 2]": 4, "[u32; 2]": 8}
        m = n * z[a] // z[b]
        val = lambda: s.c("1.5", "-0.25", "8.0") if a == "f32" else f"T({s.i(999)})" if a == "T" else s.lit(a)
        i = s.i(m)
        zero = b.startswith("[")
        out = [s.c("s(&*w);", f"s(w[{i}]);", "w.reverse();", f"w[{i}] = w[{s.i(m)}];", f"w.swap({i}, {s.i(m)});", (f"w[{i}][1] ^= 5;" if zero else f"w[{i}] ^= 5;"), "for x in w.iter_mut() { *x = Default::default(); break; }", f"s(w.iter().rev().take(3).collect::<Vec<_>>());", f"w.copy_within({s.i(m)}.., 0);", f"s(w.first() == w.last());", f"{{ let v = words::<{b}, u8>(w); v[{s.i(m * z[b])}] = {s.i(100)}; s(v.len()); }}") for _ in range(s.r.randrange(2, 6))]
        return f"let mut l = {s.c('vec!', '')}[{', '.join(val() for _ in range(n))}]; {{ let w = words::<{a}, {b}>(&mut l[..]); {' '.join(out)} }} s(l.len()); " + ("s(l.iter().map(|x| x.to_bits()).collect::<Vec<_>>());" if a == "f32" else "s(&l);")

    # Structs of arrays and structs over a list of numbers: all ways to an item, and the list afterwards.
    def laid(s):
        a, b = s.c(("u8", "B"), ("u8", "B"), ("u32", "B"), ("u32", "H"), ("u64", "H"))
        n = {"u8": 1, "u32": 4, "u64": 8}[a]
        m = s.r.randrange(2, 5)
        each = 28 if b == "H" else 5
        l = ", ".join(str(s.i(120)) for _ in range(-(-m * each // n) + s.i(2)))
        i = lambda: s.i(m)
        num = lambda: s.i(250)
        out = []
        for _ in range(s.r.randrange(3, 9)):
            x = s.c(f"w[{i()}]", f"(&mut w[{i()}])", f"w.get_mut({i()}).unwrap()", "w.first_mut().unwrap()", "w.last_mut().unwrap()", f"w.iter_mut().nth({i()}).unwrap()", f"w[{s.i(2)}..][{s.i(2) if m > 2 else 0}]", f"w.split_at_mut(1).1[{s.i(m - 1)}]", "w.split_first_mut().unwrap().0", f"w.get_unchecked_mut({i()})", f"(&mut *w.as_mut_ptr().add({i()}))")
            star = x if x[0] != "(" and x[-1] == "]" else f"(*{x})"
            fields = ["a", "b[1]", "c[0][1]", "b[0]"] if b == "B" else ["f.w[2]", "m[0][1]", "t[1].0", "f.x", "m[1][0]"]
            out.append(s.c(f"{x}.{s.c(*fields)} = {num()};", f"{x}.{s.c(*fields)} ^= {num()};", f"s({x}.key());", f"{x}.poke({num()});", f"{x}.lend()[1] = {num()};", f"s({x}.seen());", f"{star} = w[{i()}];", f"{{ let r = &mut {star}; r.poke(3); let k = *r; r.lend()[0] ^= 1; s(k == *r); s(k); }}",
                f"w.swap({i()}, {i()});", "w.reverse();", "w.rotate_left(1);", "w.sort_by_key(|x| x.key());", f"{{ let q = w[{i()}]; w[1..].fill(q); }}", f"w.copy_within(1.., 0);", f"for x in w.iter_mut().rev() {{ x.poke({num()}); if x.key() % 2 == 0 {{ continue }} *x = {{ let mut y = *x; y.lend()[1] = 4; y }}; }}",
                f"if let [x, .., y] = &mut *w {{ x.both(y); s(&*x); }}", f"{{ let (l, r) = w.split_at_mut(1); mem::swap(&mut l[0], &mut r[{s.i(m - 1)}]); s(l[0] == r[0]); r[0].both(&mut l[0]); }}", f"{{ let q = mem::replace(&mut {star}, w0); s(q); }}", "for c in w.chunks_mut(2) { c[0].poke(1); let k = c[0]; *c.last_mut().unwrap() = k; }",
                f"{{ let mut v = w.to_vec(); v[0].poke(5); v[1].lend()[0] = 7; s(w[0] == v[0]); w[..2].copy_from_slice(&v[..2]); v[0].poke(8); }}", f"s(w.iter().map(|x| x.key()).max());", f"s(&w[{i()}]);", f"{{ let {b} {{ {s.c(*(['b', 'c'] if b == 'B' else ['t', 'm']))}: z, .. }} = &mut {star}; z[0] = Default::default(); }}" if b == "B" else f"{{ let H {{ m: [x, _], f: F {{ y, .. }}, .. }} = &mut {star}; x[0] ^= 3; *y += 1; }}", f"{{ let p = &raw mut w[{i()}]; let q = &raw mut (*p).{'b' if b == 'B' else 'm'}; (*q)[0] = Default::default(); (*p).poke(2); s(*p); }}"))
        make = s.c(f"let mut l = vec![{l}];", f"let mut l = [{l}];")
        first = "let w0 = B { a: 1, b: [2, 3], c: [[4, 5]] };" if b == "B" else "let w0 = H { f: f(3), t: [T(8), T(9)], m: [[1, 2], [3, 4]] };"
        body = "\n    ".join(out)
        return f"{make} {first} {{ let w: &mut [{b}] = &mut words::<{a}, {b}>(&mut l[..])[..{m}];\n    {body}\n  }} s(&l);"

    def body(s):
        if s.r.random() < .1: return s.laid()
        if s.r.random() < .1: return s.tails()
        if s.r.random() < .35: return s.c(s.tree, s.ring, s.where, s.where, s.mixed, s.mixed)()
        k = s.i(20)
        if k < 9: return s.struct()
        if k < 12: return s.numbers()
        if k < 14: return s.union()
        if k == 14: return s.owners()
        if k == 15: return s.uninit()
        if k == 16: return " ".join(s.transmutes() for _ in range(3))
        if k < 19: return s.list()
        return s.arena()

    def prog(s):
        n = 24
        out = [HEAD] + [f"fn f{i}() {{ unsafe {{ {s.body()} }} }}\n" for i in range(n)]
        return "".join(out) + "fn main() {\n" + "".join(f'  print!("f{i}: "); f{i}(); println!();\n' for i in range(n)) + "}\n"
