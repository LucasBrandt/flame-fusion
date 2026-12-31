// The same behind generic traits and types, by value, by reference, in closures and among std's own functions that hand guards on.
#![allow(dead_code)]
use std::cell::{Ref, RefCell, RefMut};
use std::collections::binary_heap::PeekMut;
use std::collections::{BinaryHeap, HashMap};
use std::fmt::{self, Debug, Display};
use std::ops::{Deref, DerefMut, Add};
use std::sync::{Arc, Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard, PoisonError, Condvar};
// Specialised by blanket over Deref
trait Len { fn len_of(&self) -> usize; }
impl<T> Len for Ref<'_, Vec<T>> { fn len_of(&self) -> usize { self.len() } }
impl<T> Len for RefMut<'_, Vec<T>> { fn len_of(&self) -> usize { self.len() + 100 } }
impl<T> Len for Vec<T> { fn len_of(&self) -> usize { self.len() + 1000 } }
impl Len for str { fn len_of(&self) -> usize { self.len() + 5000 } }
// guards of an Option, enum, struct
#[derive(Debug, Clone, PartialEq, Default)] enum E { #[default] A, B(i32) }
trait T1 { fn t1(&self) -> String; fn set(&mut self) {} }
impl T1 for Ref<'_, E> { fn t1(&self) -> String { format!("ref {:?}", self) } }
impl T1 for RefMut<'_, E> { fn t1(&self) -> String { format!("mut {:?}", self) } fn set(&mut self) { **self = E::B(7); } }
impl T1 for E { fn t1(&self) -> String { format!("E {:?}", self) } fn set(&mut self) { *self = E::B(9); } }
// by &
impl<'a, 'b> Add<i32> for W<'a, 'b, RefMut<'b, i32>> { type Output = i32; fn add(self, o: i32) -> i32 { **self.0 + o } }
impl<'a, 'b> Add<i32> for W<'a, 'b, Ref<'b, i32>> { type Output = i32; fn add(self, o: i32) -> i32 { **self.0 * o } }
struct W<'a, 'b, G>(&'a G, std::marker::PhantomData<&'b ()>);
// generic lock trait like lock_api
trait RawLock { type T; type Read<'a>: Deref<Target = Self::T> where Self: 'a; type Write<'a>: DerefMut<Target = Self::T> where Self: 'a;
  fn r(&self) -> Self::Read<'_>; fn w(&self) -> Self::Write<'_>; }
impl<T> RawLock for RwLock<T> { type T = T; type Read<'a> = RwLockReadGuard<'a, T> where T: 'a; type Write<'a> = RwLockWriteGuard<'a, T> where T: 'a;
  fn r(&self) -> RwLockReadGuard<'_, T> { self.read().unwrap_or_else(PoisonError::into_inner) } fn w(&self) -> RwLockWriteGuard<'_, T> { self.write().unwrap() } }
impl<T> RawLock for RefCell<T> { type T = T; type Read<'a> = Ref<'a, T> where T: 'a; type Write<'a> = RefMut<'a, T> where T: 'a;
  fn r(&self) -> Ref<'_, T> { self.borrow() } fn w(&self) -> RefMut<'_, T> { self.borrow_mut() } }
fn bump<L: RawLock>(l: &L) -> String where L::T: Display + Copy + Add<Output = L::T> { { let mut g = l.w(); let v = *g; *g = v + v; } format!("{} {}", l.r().deref(), std::any::type_name::<L::Read<'_>>().split('<').next().unwrap()) }
enum Any<'a> { R(Ref<'a, i32>), M(RefMut<'a, i32>), L(MutexGuard<'a, i32>) }
impl<'a> From<Ref<'a, i32>> for Any<'a> { fn from(r: Ref<'a, i32>) -> Self { Any::R(r) } }
impl<'a> From<RefMut<'a, i32>> for Any<'a> { fn from(r: RefMut<'a, i32>) -> Self { Any::M(r) } }
impl<'a> From<MutexGuard<'a, i32>> for Any<'a> { fn from(r: MutexGuard<'a, i32>) -> Self { Any::L(r) } }
impl Debug for Any<'_> { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { match self { Any::R(r) => write!(f, "R{r}"), Any::M(r) => write!(f, "M{r}"), Any::L(r) => write!(f, "L{r}") } } }
fn any<'a>(x: impl Into<Any<'a>>) -> String { format!("{:?}", x.into()) }
mod tables { use super::*; pub trait N { const NAME: &'static str; } 
 impl<T: ?Sized> N for Ref<'_, T> { const NAME: &'static str = "Ref"; } impl<T: ?Sized> N for RefMut<'_, T> { const NAME: &'static str = "RefMut"; }
 impl<T: ?Sized> N for MutexGuard<'_, T> { const NAME: &'static str = "MutexGuard"; } impl<T: ?Sized> N for RwLockReadGuard<'_, T> { const NAME: &'static str = "Read"; } impl<T: ?Sized> N for RwLockWriteGuard<'_, T> { const NAME: &'static str = "Write"; }
 impl<T: Ord> N for PeekMut<'_, T> { const NAME: &'static str = "PeekMut"; }
 impl<A: N, B: N> N for (A, B) { const NAME: &'static str = "pair"; } impl<A: N> N for Option<A> { const NAME: &'static str = A::NAME; } }
use tables::N;
fn nm<X: N>(_: &X) -> &'static str { X::NAME }
struct Holder<G> { g: G }
impl<G: N + Deref> Holder<G> where G::Target: Debug { fn show(&self) -> String { format!("{}={:?}", G::NAME, &*self.g) } }
trait Zip2 { fn z(self) -> String; }
impl Zip2 for Ref<'_, String> { fn z(self) -> String { "ref by value".into() } }
impl Zip2 for &RefMut<'_, String> { fn z(self) -> String { "& refmut".into() } }
impl Zip2 for &mut MutexGuard<'_, String> { fn z(self) -> String { self.push('!'); format!("&mut mutex {}", self) } }
impl Zip2 for &String { fn z(self) -> String { "& string".into() } }
fn main() {
    let v = RefCell::new(vec![1, 2]);
    println!("{}", v.borrow().len_of()); println!("{}", v.borrow_mut().len_of()); println!("{}", (*v.borrow()).len_of());
    let s = RefCell::new(String::from("abc")); println!("{}", s.borrow().len_of());
    let e = RefCell::new(E::A);
    println!("{}", e.borrow().t1()); { let mut g = e.borrow_mut(); g.set(); println!("{}", g.t1()); (*g).set(); println!("{} {}", g.t1(), (*g).t1()); }
    let n = RefCell::new(5); println!("{}", W(&n.borrow(), Default::default()) + 3); println!("{}", W(&n.borrow_mut(), Default::default()) + 3);
    println!("{} {}", bump(&n), bump(&RwLock::new(2.5)));
    let m = Mutex::new(8); println!("{} {}", any(n.borrow()), any(m.lock().unwrap())); println!("{}", any(n.borrow_mut()));
    let a = Arc::new(RwLock::new(HashMap::from([("k", 1)]))); println!("{} {}", nm(&a.read().unwrap()), nm(&s.borrow())); println!("{}", nm(&a.write().unwrap()));
    println!("{}", nm(&(n.borrow(), m.lock().unwrap()))); println!("{}", nm(&Some(m.lock().unwrap())));
    let mut h = BinaryHeap::from([3, 9]); println!("{}", h.peek_mut().map(|g| nm(&g)).unwrap()); println!("{}", nm(&h.peek_mut()));
    println!("{}", Holder { g: s.borrow() }.show()); println!("{}", Holder { g: s.borrow_mut() }.show()); println!("{}", Holder { g: m.lock().unwrap() }.show());
    println!("{}", s.borrow().z()); println!("{}", s.borrow_mut().z()); let ms = Mutex::new(String::from("q")); println!("{}", ms.lock().unwrap().z()); println!("{}", (&*ms.lock().unwrap()).z());
    let c = Condvar::new(); let g = c.wait_while(m.lock().unwrap(), |x| { *x += 100; *x < 12 }).unwrap(); println!("{} {}", nm(&g), g); drop(g);
    let (g, t) = c.wait_timeout(m.lock().unwrap(), std::time::Duration::from_millis(1)).unwrap(); println!("{} {}", nm(&g), t.timed_out()); drop(g);
    let r: Ref<[i32]> = Ref::map(v.borrow(), |v| &v[..]); println!("{} {:?}", nm(&r), r); let r2 = Ref::clone(&r); println!("{}", nm(&r2)); drop((r, r2));
    let u: RefMut<str> = RefMut::map(s.borrow_mut(), |x| x.as_mut_str()); println!("{} {}", nm(&u), u.len_of()); drop(u);
    let r = RefCell::new([1, 2, 3]); let g: Ref<[i32]> = r.borrow(); println!("{} {}", nm(&g), g.len());
}
