// Which impl it is, of several for types that are nearly the same: references to references, slices next to Vecs,
// a Box next to what is in it, unsized types, and type parameters that might be all of these.
#![allow(warnings)]

mod k1 {
trait A { const K: usize; } impl A for () { const K: usize = 3; } impl<T: A> A for (T,) { const K: usize = 1 + T::K; } fn ks<T: A>(_: &T) -> usize { T::K + 1 } pub fn main() { println!("{} {} {}", ks(&()), <()>::K, <((),) as A>::K); }
}

mod k10 {
use std::rc::Rc; trait W { fn w(&self) -> String; }
impl W for () { fn w(&self) -> String { "u".into() } } impl<T: W + ?Sized> W for Rc<T> { fn w(&self) -> String { format!("Rc {}", (**self).w()) } } impl W for Box<dyn W> { fn w(&self) -> String { format!("Box {}", (**self).w()) } }
fn h<T: W + ?Sized>(x: &&T) -> String { x.w() } fn g<T: W + ?Sized>(x: &T) -> String { x.w() }
pub fn main() { let x: Rc<dyn W> = Rc::new(()); println!("{} {} {}", x.w(), h(&&x), g(&x)); println!("{} {}", h(&&*x), g(&*x)); let b: Box<dyn W> = Box::new(()); println!("{} {} {}", b.w(), h(&&b), g(&b)); println!("{} {}", h(&&*b), g(&*b)); }
}

mod k11 {
use std::rc::Rc; use std::fmt::{Debug, Display}; trait W { fn w(&self) -> String; }
#[derive(Clone, Copy, Debug)] enum E { A } impl W for E { fn w(&self) -> String { "E".into() } } impl W for i32 { fn w(&self) -> String { "i32".into() } }
impl<T: W> W for Box<T> { fn w(&self) -> String { format!("Box {}", (**self).w()) } } impl<T: W> W for Vec<T> { fn w(&self) -> String { format!("Vec {}", self[0].w()) } } impl<T: W, U: W> W for (T, U) { fn w(&self) -> String { format!("({}, {})", self.0.w(), self.1.w()) } } impl<T: W> W for Option<T> { fn w(&self) -> String { format!("Some {}", self.as_ref().unwrap().w()) } } impl<T: W> W for [T; 1] { fn w(&self) -> String { format!("[{}]", self[0].w()) } }
impl<T: W + ?Sized> W for &T { fn w(&self) -> String { format!("&{}", (**self).w()) } }
#[derive(Debug)] struct G<T>(T); impl<T: W> W for G<T> { fn w(&self) -> String { format!("G {}", self.0.w()) } } impl<T: W> Display for G<T> { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "{}", self.0.w()) } }
fn dy(x: &dyn W) -> String { x.w() } fn di(x: &dyn Display) -> String { x.to_string() } fn mv(x: Box<dyn W>) -> String { x.w() }
pub fn main() { let b = || Box::new(E::A); println!("{} {} {} {} {}", dy(&vec![b()]), dy(&(b(), 1)), dy(&Some(b())), dy(&[b()]), dy(&G(b()))); println!("{} {}", di(&G(b())), di(&G(vec![b()]))); println!("{} {} {}", mv(Box::new(vec![b()])), mv(Box::new(G(b()))), mv(Box::new(b())));
 let v: Vec<Box<dyn W>> = vec![Box::new(1), Box::new(b()), Box::new(&1), Box::new(Some(Box::new(2)))]; for x in &v { println!("{}", x.w()); } let r: Rc<dyn W> = Rc::new(Some(Box::new(1))); println!("{}", r.w()); let x = Box::new(b()); let d: &dyn W = &*x; println!("{}", d.w()); let d: &dyn W = &x; println!("{}", d.w()); let q: [&dyn W; 2] = [&x, &1]; println!("{}", q[0].w()); }
}

mod k12 {
trait W { fn w(&self) -> String; fn by(self) -> String where Self: Sized { self.w() } }
impl W for String { fn w(&self) -> String { "S".into() } } impl W for bool { fn w(&self) -> String { "b".into() } } impl<T: W> W for Vec<T> { fn w(&self) -> String { "Vec".into() } }  
impl W for u8 { fn w(&self) -> String { "u8".into() } } impl<T: W + ?Sized> W for &mut T { fn w(&self) -> String { format!("&mut {}", (**self).w()) } }
impl<T: W + ?Sized> W for &T { fn w(&self) -> String { format!("&{}", (**self).w()) } }
pub fn main() { let x = String::new(); println!("{}", [&x].iter().map(|e| e.w()).collect::<String>()); let x = vec![true]; println!("{}", [&x].iter().map(|e| e.w()).collect::<String>()); for e in [&x].iter() { println!("{}", e.w()); } let mut u = 2u8;  println!("{}", W::by(&mut *&mut u)); }
}

mod k14 {
trait W { fn w(&self) -> String; }
impl W for bool { fn w(&self) -> String { "b".into() } } impl<T: W> W for &[T] { fn w(&self) -> String { "&[]".into() } } impl<T: W> W for [T] { fn w(&self) -> String { "[]".into() } }
pub fn main() { let x: Vec<bool> = Vec::new(); let v = [&x, &x]; println!("2 {}", v[0].w());  }
}

mod k15 {
trait W { fn w(&self) -> String; }
impl W for bool { fn w(&self) -> String { "b".into() } } impl<T: W> W for &[T] { fn w(&self) -> String { "&[]".into() } } impl<T: W> W for [T] { fn w(&self) -> String { "[]".into() } }
pub fn main() { let x = vec![true]; let a = &x; let v = [a]; println!("2 {}", v[0].w()); let b = v[0]; println!("3 {}", b.w()); let t = (a, 1); println!("4 {}", t.0.w()); let c = Some(a).unwrap(); println!("5 {}", c.w()); println!("6 {}", a.w()); let d = &x; println!("7 {}", d.w()); let e: &Vec<bool> = &x; println!("8 {}", e.w()); let f = &e; println!("9 {}", f.w()); }
}

mod k2 {
use std::rc::Rc; trait W { fn w(&self) -> String; }
impl W for () { fn w(&self) -> String { "u".into() } } impl<T: W + ?Sized> W for &T { fn w(&self) -> String { format!("&{}", (**self).w()) } }
pub fn main() { let x: Box<dyn W> = Box::new(()); println!("{}", x.w()); let x: Rc<dyn W> = Rc::new(()); println!("{}", x.w()); println!("{}", (&x).w()); let r: &dyn W = &(); println!("{} {}", r.w(), (&r).w()); }
}

mod k4 {
use std::rc::Rc; trait W { fn w(&self) -> String; }
impl W for str { fn w(&self) -> String { "str".into() } } impl W for f64 { fn w(&self) -> String { "f64".into() } } impl W for i32 { fn w(&self) -> String { "i32".into() } } impl<T: W> W for Vec<T> { fn w(&self) -> String { "vec".into() } }
impl<T: W + ?Sized> W for &T { fn w(&self) -> String { format!("&{}", (**self).w()) } } impl<T: W + ?Sized> W for &mut T { fn w(&self) -> String { format!("&mut {}", (**self).w()) } }
pub fn main() { let mut a = "x"; let mut x = &mut a; println!("{}", x.w()); println!("{}", (&x).w()); println!("{}", (&&x).w()); let mut f = 1.5; let mut x = &mut f; println!("{} {} {}", x.w(), (&x).w(), (&&x).w()); println!("{}", [&x].iter().map(|e| e.w()).collect::<String>()); let mut v = vec![1]; let x = &mut v; println!("{} {} {}", x.w(), (&x).w(), (&&x).w()); }
}

mod k5 {
use std::rc::Rc; trait W { fn w(&self) -> String; }
impl W for str { fn w(&self) -> String { "str".into() } } impl<T: W + ?Sized> W for &T { fn w(&self) -> String { format!("&{}", (**self).w()) } }
fn g<T: W>(x: &T) -> String { x.w() } pub fn main() { let x = "s"; println!("{}", (&x).w()); println!("{}", g(&x)); println!("{}", x.w()); }
}

mod k6 {
use std::rc::Rc; trait W { fn w(&self) -> String; }
impl W for u8 { fn w(&self) -> String { "u8".into() } } impl<T: W> W for Vec<T> { fn w(&self) -> String { format!("Vec {}", self.len()) } } impl<T: W> W for [T] { fn w(&self) -> String { format!("slice {}", self.len()) } } impl<T: W + ?Sized> W for &T { fn w(&self) -> String { format!("&{}", (**self).w()) } }
fn h<T: W + ?Sized>(x: &&T) -> String { x.w() } fn g<T: W + ?Sized>(x: &T) -> String { x.w() }
pub fn main() { let x = vec![1u8]; println!("{} {} {}", x.w(), (&x).w(), (&&x).w()); println!("{} {}", h(&&x), h(&&x[..])); println!("{} {} {}", g(&x), g(&x[..]), g(&&x[..])); let s = &x[..]; println!("{} {} {}", s.w(), (&s).w(), (&&s).w()); let a = [1u8]; println!("{} {}", a.w(), (&a).w()); }
}

mod k7 {
use std::rc::Rc; trait W { fn w(&self) -> String; }
impl W for bool { fn w(&self) -> String { "b".into() } } impl<T: W> W for &mut [T] { fn w(&self) -> String { format!("&mut [] {}", self[0].w()) } } impl<T: W> W for Vec<T> { fn w(&self) -> String { format!("Vec {}", self[0].w()) } } impl<T: W> W for &[T] { fn w(&self) -> String { format!("&[] {}", self[0].w()) } } impl<T: W> W for Box<T> { fn w(&self) -> String { format!("Box {}", (**self).w()) } }
pub fn main() { let mut a = [true]; let x = vec![&mut a[..]]; println!("{}", x.w()); println!("{}", (&x).w()); println!("{}", (&&x).w()); let v = vec![true]; println!("{} {} {}", v.w(), (&v).w(), (&&v).w()); println!("{} {}", (&v[..]).w(), (&&v[..]).w()); let b: Box<&[bool]> = Box::new(&v[..]); println!("{} {}", b.w(), (&b).w()); }
}

mod k8 {
use std::rc::Rc; trait W { fn w(&self) -> String; }
#[derive(Clone, Copy)] enum E { A } impl W for E { fn w(&self) -> String { "E".into() } } impl<T: W> W for Box<T> { fn w(&self) -> String { format!("Box {}", (**self).w()) } } impl<T: W> W for &mut T { fn w(&self) -> String { format!("&mut {}", (**self).w()) } } impl<T: W> W for &T { fn w(&self) -> String { format!("&{}", (**self).w()) } }
fn dy(x: &dyn W) -> String { x.w() } fn both<T: W>(x: &T) -> String { let y: &dyn W = x; format!("{} {}", y.w(), T::w(x)) }
pub fn main() { let mut b = Box::new(E::A); let x = &mut b; println!("{}", dy(&x)); println!("{}", both(&x)); println!("{}", (&&x).w()); println!("{}", x.w()); }
}

mod za {
use std::rc::Rc;
trait W { fn w(&self) -> String; fn d(&self) -> String { format!("dflt {}", self.w()) } fn m(&mut self) -> String { format!("dm {}", self.w()) } }
impl W for String { fn w(&self) -> String { "S".into() } fn d(&self) -> String { "dS".into() } fn m(&mut self) -> String { "mS".into() } }
impl<T: W> W for Box<T> { fn w(&self) -> String { format!("Box {}", (**self).w()) } }
impl<T: W> W for &T { fn w(&self) -> String { format!("&{}", (**self).w()) } }
impl W for bool { fn w(&self) -> String { "bool".into() } }
impl W for () { fn w(&self) -> String { "unit".into() } }
fn cl<T: W>(f: impl Fn() -> T) -> String { f().w() }
fn gv<T: W>(mut x: T) -> String { let a = x.m(); a + &x.d() }
fn mu<T: W + ?Sized>(x: &mut T) -> String { x.m() }
fn dy(x: &dyn W) -> String { x.d() + &x.w() }
struct U; impl W for U { fn w(&self) -> String { "U".into() } }
pub fn main() { more::main();
  let mut x: Box<String> = Box::new(String::new());
  println!("1 {} {}", x.d(), <Box<String>>::d(&x));
  println!("1 {}", dy(&x)); println!("1 {}", mu(&mut x)); println!("1 {}", x.m()); println!("1 {}", gv(x));
  let b = true; println!("2 {}", cl(|| &b)); println!("2 {}", gv(b));
  let s = String::new(); println!("3 {}", cl(|| &s)); let f = || &s; println!("3 {}", f().w()); println!("3 {}", [&s].iter().map(|e| e.w()).collect::<String>()); println!("3 {}", [&s].iter().map(|e| e.d()).collect::<String>());
  let mut u = (); println!("4 {}", mu(&mut u)); let mut c = 5; 
  let r: Rc<dyn W> = Rc::new(()); println!("5 {}", r.w()); println!("5 {}", (&r).w()); println!("5 {}", r.d()); let q: Box<dyn W> = Box::new(()); println!("5 {}", q.w()); println!("5 {}", q.d());
  let q: Box<dyn W> = Box::new(Box::new(U)); println!("6 {} {}", q.w(), q.d());
  let v: Vec<Box<U>> = vec![Box::new(U)]; for x in &v { println!("7 {} {} {}", x.w(), (**x).w(), (&x).w()); } println!("7 {}", v.iter().map(|x| x.w()).collect::<String>()); println!("7 {}", v.iter().map(W::w).collect::<String>());
}
#[allow(dead_code)]
mod more { use super::W;
fn a<T: W, F: Fn() -> Option<T>>(f: &F) -> String { f().unwrap().w() }
fn b<T: W, U, F: FnMut(U) -> T>(mut f: F, u: U) -> String { let x = f(u); x.w() + &(&x).w() }
fn c<T: W>(f: Box<dyn Fn() -> T>) -> String { f().w() }
fn d<T: W>(f: fn(T) -> T, t: T) -> String { f(t).w() }
fn e<T: W>(v: &[T], f: impl Fn(&T) -> &T) -> String { v.iter().map(|x| f(x).w()).collect() }
fn g<T: W>(v: Vec<T>) -> String { v.iter().map(|x| x.w()).collect::<String>() + &v.first().unwrap().w() + &v[0].w() + &v.into_iter().next().unwrap().w() }
pub fn main() { let t = true; println!("{} {} {} {} {} {}", a(&|| Some(&t)), b(|_| &t, 1), c(Box::new(|| &true)), d(|x| x, &t), e(&[&t], |x| x), g(vec![&t])); }
}
}

mod zb {
trait W { fn w(&self) -> String; fn d(&self) -> String { format!("dflt {}", self.w()) } }
impl W for String { fn w(&self) -> String { "S".into() } fn d(&self) -> String { "dS".into() } }
impl<T: W> W for Box<T> { fn w(&self) -> String { format!("Box {}", (**self).w()) } }
fn gv<T: W>(x: T) -> String { x.d() }
pub fn main() {
  let x: Box<String> = Box::new(String::new());
  println!("1 {}", gv(x));
}
}

fn main() {
    k1::main();
    k10::main();
    k11::main();
    k12::main();
    k14::main();
    k15::main();
    k2::main();
    k4::main();
    k5::main();
    k6::main();
    k7::main();
    k8::main();
    za::main();
    zb::main();
}
