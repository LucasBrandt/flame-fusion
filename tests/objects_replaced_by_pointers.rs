use std::collections::*;
use std::cell::*;
use std::rc::Rc;
use std::fmt::Debug;
trait Shape { fn n(&self) -> u32; fn grow(&mut self) { } fn into(self: Box<Self>) -> u32 { 0 } }
#[derive(Debug, Clone, PartialEq)] struct A(u32);
struct B { x: u32, y: String }
#[derive(Debug, Clone, PartialEq)] enum E { P, Q(u32) }
impl Shape for A { fn n(&self) -> u32 { self.0 } fn grow(&mut self) { self.0 += 10; } fn into(self: Box<Self>) -> u32 { self.0 } }
impl Shape for B { fn n(&self) -> u32 { self.x + self.y.len() as u32 } fn grow(&mut self) { self.y.push('!'); self.x += 100 } fn into(self: Box<Self>) -> u32 { self.x } }
impl Shape for E { fn n(&self) -> u32 { match self { E::P => 1000, E::Q(n) => *n } } fn grow(&mut self) { *self = match self { E::P => E::Q(1), E::Q(n) => E::Q(*n * 2) } } }
impl Shape for u32 { fn n(&self) -> u32 { *self } fn grow(&mut self) { *self += 1; } }
type S = Box<dyn Shape>;
fn a(n: u32) -> S { Box::new(A(n)) }
fn b(n: u32) -> S { Box::new(B { x: n, y: "abc".to_string() }) }
fn e(n: u32) -> S { if n == 0 { Box::new(E::P) } else { Box::new(E::Q(n)) } }
fn i(n: u32) -> S { Box::new(n) }
fn all(v: &[S]) -> String { v.iter().map(|x| x.n().to_string()).collect::<Vec<_>>().join(" ") }
use std::ptr;
fn set(x: &mut S, n: u32) { *x = b(n); }
struct H { s: S, v: Vec<S>, n: u32 }
fn main() { unsafe {
    let p: *mut S = Box::into_raw(Box::new(a(1))); println!("{}", (*p).n()); *p = b(2); println!("{}", (*p).n()); { let r = &mut *p; *r = i(3); r.grow(); set(r, 4); } println!("{}", (*p).n()); let old = ptr::replace(p, e(5)); println!("{} {}", old.n(), (*p).n()); (*p).grow(); set(&mut *p, 6); let v = *Box::from_raw(p); println!("{}", v.n());
    let mut x = a(1); let q = &mut x as *mut S; *q = b(1); (*q).grow(); println!("{}", x.n()); let q = &raw mut x; set(&mut *q, 9); println!("{}", x.n()); let mut y = i(4); ptr::swap(&mut x, &mut y); println!("{} {}", x.n(), y.n()); ptr::swap(&raw mut x, &raw mut y); println!("{} {}", x.n(), y.n());
    let mut h = H { s: a(1), v: vec![a(2), b(3)], n: 7 }; let hp = &mut h as *mut H; (*hp).s = b(5); let sp = &mut (*hp).s as *mut S; *sp = e(6); set(&mut *sp, 7); println!("{}", h.s.n()); let vp = h.v.as_mut_ptr(); *vp.add(1) = a(8); ptr::swap(vp, vp.add(1)); set(&mut *vp, 1); println!("{}", all(&h.v)); let e2 = ptr::read(vp); ptr::write(vp, i(3)); println!("{} {}", e2.n(), all(&h.v)); println!("{}", h.n);
    let d: *mut dyn Shape = &mut *h.s; (*d).grow(); println!("{}", h.s.n()); let d = Box::into_raw(h.s); (*d).grow(); let r = &mut *d; r.grow(); let mut s = Box::from_raw(d); s.grow(); println!("{}", s.n()); let r = &mut s; *r = e(0); println!("{}", s.n());
    let mut m = std::mem::MaybeUninit::<S>::uninit(); m.write(a(5)); { let r = m.assume_init_mut(); *r = b(5); r.grow(); } println!("{}", m.assume_init().n()); let c = UnsafeCell::new(a(1)); *c.get() = b(1); { let r = &mut *c.get(); *r = i(1); r.grow(); } println!("{}", c.into_inner().n());
    let mut cb: Box<dyn FnMut(u32) -> u32> = Box::new(|x| x + 1); let ud = &mut cb as *mut Box<dyn FnMut(u32) -> u32> as *mut u8; { let f = &mut *(ud as *mut Box<dyn FnMut(u32) -> u32>); println!("{}", f(1)); *f = Box::new(|x| x * 10); println!("{}", f(2)); } println!("{}", cb(3));
    let mut md = std::mem::ManuallyDrop::new(a(1)); *md = b(1); md.grow(); { let r: &mut S = &mut md; *r = i(2); } println!("{}", std::mem::ManuallyDrop::into_inner(md).n()); let mut nn = ptr::NonNull::from(&mut x); *nn.as_mut() = a(3); { let r = nn.as_mut(); *r = e(2); r.grow(); } println!("{}", x.n());
    let same = ptr::eq(&x, nn.as_ptr()); println!("{}", same); let (k, l) = (&x as *const S as usize, &y as *const S as usize); println!("{} {}", k == l, (k as isize - l as isize) % 8); let xs = [a(1), b(2), i(3)]; println!("{}", &xs[2] as *const S as usize - &xs[0] as *const S as usize);
} }
