// Which of std's traits each kind of guard has, where that decides whose method it is; and guards in lists, objects and halves.
use std::cell::{Ref, RefCell, RefMut};
use std::collections::{BinaryHeap, binary_heap::PeekMut};
use std::ops::{Deref, DerefMut};
use std::fmt::{Debug, Display};
use std::sync::{Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};
struct W<T>(T);
trait No { fn q(&self) -> &'static str { "no" } }
macro_rules! asks { ($($m:ident $t:path;)*) => { $( mod $m { #[allow(unused_imports)] use super::*; pub struct A<'a, T: ?Sized>(pub &'a T); impl<T: $t + ?Sized> A<'_, T> { pub fn q(&self) -> &'static str { "yes" } } impl<T: ?Sized> No for A<'_, T> {} } )* } }
asks! { dm DerefMut; de Deref; di Display; db Debug; se Send; sy Sync; un Unpin; us std::panic::UnwindSafe; rs std::panic::RefUnwindSafe; po PartialOrd; }
macro_rules! row { ($name:expr, $x:expr) => { println!("{} {} {} {} {} {} {} {} {} {} {}", $name, dm::A(&$x).q(), de::A(&$x).q(), di::A(&$x).q(), db::A(&$x).q(), se::A(&$x).q(), sy::A(&$x).q(), un::A(&$x).q(), us::A(&$x).q(), rs::A(&$x).q(), po::A(&$x).q()); } }
trait Spec { fn s(&self) -> &'static str; }
impl<T: DerefMut> Spec for W<T> { fn s(&self) -> &'static str { "can write" } }
impl<T: Deref> Spec for &W<T> { fn s(&self) -> &'static str { "can read" } }
trait Via { fn via(&self) -> String; }
impl<T: Display, G: Deref<Target = T>> Via for W<G> { fn via(&self) -> String { format!("<{}>", *self.0) } }
fn both<T: ?Sized + Debug, R: Deref<Target = T>, X: DerefMut<Target = T>>(r: R, mut w: X, f: impl Fn(&mut T)) { f(&mut w); println!("{:?} {:?}", &*r, &*w); }
fn pick(a: bool, c: &RefCell<i32>) -> Box<dyn Deref<Target = i32> + '_> { if a { Box::new(c.borrow()) } else { Box::new(c.borrow_mut()) } }
struct S { a: i32, b: String }
fn main() {
    let c = RefCell::new(1); let m = Mutex::new(2); let w = RwLock::new(3); let mut h = BinaryHeap::from([4]); let o = Mutex::new(std::cell::Cell::new(1)); let ow = RwLock::new(std::rc::Rc::new(1));
    { let g: Ref<i32> = c.borrow(); row!("Ref", g); println!("{} {}", (&W(g)).s(), "-"); }
    { let g: RefMut<i32> = c.borrow_mut(); row!("RefMut", g); println!("{}", (&W(g)).s()); }
    { let g: MutexGuard<i32> = m.lock().unwrap(); row!("Mutex", g); println!("{}", (&W(g)).s()); }
    { let g: RwLockReadGuard<i32> = w.read().unwrap(); row!("Read", g); println!("{}", (&W(g)).s()); }
    { let g: RwLockWriteGuard<i32> = w.write().unwrap(); row!("Write", g); println!("{} ", (&W(g)).s()); }
    { let g: PeekMut<i32> = h.peek_mut().unwrap(); row!("Peek", g); println!("{}", (&W(g)).s()); }
    { let g = o.lock().unwrap(); row!("cell", g); } { let g = ow.read().unwrap(); row!("rc", g); } { let g = ow.write().unwrap(); row!("rcw", g); }
    println!("{}{}", W(c.borrow()).via(), W(m.lock().unwrap()).via());
    both(c.borrow(), m.lock().unwrap(), |x| *x += 1); both(w.read().unwrap(), c.borrow_mut(), |x| *x += 1);
    println!("{}", **pick(true, &c)); println!("{}", **pick(false, &c));
    let s = RefCell::new(S { a: 1, b: "x".into() });
    { let (mut a, mut b) = RefMut::map_split(s.borrow_mut(), |s| (&mut s.a, &mut s.b)); *a += 5; b.push('y'); println!("{a}{b} {}", s.try_borrow().is_err()); drop(a); println!("{}", s.try_borrow().is_err()); }
    { let r = Ref::map(s.borrow(), |s| &s.b); let r2 = Ref::clone(&r); drop(r); println!("{} {} {}", r2, r2.len(), s.try_borrow_mut().is_err()); drop(r2); println!("{}", s.try_borrow_mut().is_err()); }
    match Ref::filter_map(s.borrow(), |s| (s.a > 100).then_some(&s.a)) { Ok(r) => println!("{r}"), Err(r) => println!("not {}", r.b) }
    let l = [m.lock().unwrap()]; for g in &l { println!("{}", **g + 1); } let [mut g] = l; *g = 50; let k: MutexGuard<i32> = g; drop(k); println!("{:?} {:?}", m, c);
    let v: Vec<RwLockReadGuard<i32>> = (0..3).map(|_| w.read().unwrap()).collect(); println!("{} {:?}", v.iter().map(|g| **g).sum::<i32>(), v);
    println!("{}", *c.borrow() == *m.lock().unwrap());
}
