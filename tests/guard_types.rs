// Ref, RefMut, the guards of locks and PeekMut are types of their own: each may have its impl of a trait, and those without go on to what they lead to.
use std::cell::{Ref, RefCell, RefMut};
use std::collections::binary_heap::PeekMut;
use std::collections::BinaryHeap;
use std::fmt::{Debug, Display};
use std::ops::Deref;
use std::rc::Rc;
use std::sync::{Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};
trait Kind { const N: u8; type Out: Debug + Default; fn kind(&self) -> String; fn plain(&self) -> String { format!("[{}]", self.kind()) } fn made() -> Self::Out { Default::default() } }
impl<T: Display> Kind for Ref<'_, T> { const N: u8 = 1; type Out = u8; fn kind(&self) -> String { format!("Ref {}", **self) } }
impl<T: Display> Kind for RefMut<'_, T> { const N: u8 = 2; type Out = String; fn kind(&self) -> String { format!("RefMut {}", **self) } }
impl<T: Display> Kind for MutexGuard<'_, T> { const N: u8 = 3; type Out = char; fn kind(&self) -> String { format!("Mutex {}", **self) } fn plain(&self) -> String { "own".into() } }
impl<T: Display> Kind for RwLockReadGuard<'_, T> { const N: u8 = 4; type Out = bool; fn kind(&self) -> String { format!("Read {}", **self) } }
impl<T: Display> Kind for RwLockWriteGuard<'_, T> { const N: u8 = 5; type Out = f64; fn kind(&self) -> String { format!("Write {}", **self) } }
impl<T: Display + Ord> Kind for PeekMut<'_, T> { const N: u8 = 6; type Out = (); fn kind(&self) -> String { format!("Peek {}", **self) } }
impl Kind for i32 { const N: u8 = 0; type Out = Option<u8>; fn kind(&self) -> String { format!("i32 {}", self) } }
fn say<K: Kind>(k: K) { println!("{} {} {} {:?}", k.kind(), k.plain(), K::N, K::made()); }
fn lent<K: Kind + ?Sized>(k: &K) where K::Out: Debug { println!("lent {} {}", k.kind(), std::any::type_name::<K::Out>()); }
trait Obj { fn who(&self) -> &'static str; fn both(&self) -> String { self.who().to_uppercase() } }
impl Obj for Ref<'_, i32> { fn who(&self) -> &'static str { "ref" } }
impl Obj for RefMut<'_, i32> { fn who(&self) -> &'static str { "refmut" } }
impl Obj for MutexGuard<'_, i32> { fn who(&self) -> &'static str { "mutex" } }
impl Obj for RwLockReadGuard<'_, i32> { fn who(&self) -> &'static str { "read" } fn both(&self) -> String { "r".into() } }
trait Add { fn add(&mut self); fn told(&self) -> String; }
impl Add for i32 { fn add(&mut self) { *self += 1; } fn told(&self) -> String { format!("an i32 {self}") } }
impl Add for RefMut<'_, i32> { fn add(&mut self) { **self += 10; } fn told(&self) -> String { format!("a RefMut {self}") } }
impl Add for MutexGuard<'_, i32> { fn add(&mut self) { **self += 100; } fn told(&self) -> String { format!("a MutexGuard {self}") } }
struct W<T>(T);
impl W<Ref<'_, i32>> { fn of(&self) -> i32 { *self.0 } }
impl W<RefMut<'_, i32>> { fn of(&self) -> i32 { *self.0 * 2 } }
impl<'a> From<Ref<'a, i32>> for W<i32> { fn from(r: Ref<'a, i32>) -> Self { W(*r) } }
impl<'a> From<RefMut<'a, i32>> for W<i32> { fn from(mut r: RefMut<'a, i32>) -> Self { *r += 1; W(-*r) } }
impl From<MutexGuard<'_, i32>> for W<i32> { fn from(r: MutexGuard<i32>) -> Self { W(*r * 100) } }
trait Lock { type G<'a>: Deref<Target = i32> where Self: 'a; fn get(&self) -> Self::G<'_>; }
impl Lock for RefCell<i32> { type G<'a> = Ref<'a, i32>; fn get(&self) -> Ref<'_, i32> { self.borrow() } }
impl Lock for Mutex<i32> { type G<'a> = MutexGuard<'a, i32>; fn get(&self) -> MutexGuard<'_, i32> { self.lock().unwrap() } }
fn through<L: Lock>(l: &L) -> String where for<'a> L::G<'a>: Kind { l.get().kind() }
fn main() {
    let c = RefCell::new(3); let m = Mutex::new(4); let w = RwLock::new(5); let mut h = BinaryHeap::from([6, 1]);
    say(c.borrow()); say(c.borrow_mut()); say(m.lock().unwrap()); say(w.read().unwrap()); say(w.write().unwrap()); say(h.peek_mut().unwrap());
    lent(&c.borrow()); lent(&c.borrow_mut()); lent(&*c.borrow()); lent(&*w.write().unwrap());
    say(Ref::clone(&c.borrow())); say(Ref::map(c.borrow(), |x| x)); { let q = c.borrow(); let _ = q; } say(RefMut::map(c.borrow_mut(), |x| x));
    { let (a, b) = Ref::map_split(c.borrow(), |x| (x, x)); say(a); say(b); }
    say(RwLockWriteGuard::downgrade(w.write().unwrap()));
    if let Ok(g) = c.try_borrow() { say(g); }
    if let Ok(g) = c.try_borrow_mut() { println!("{}", g.kind()); }
    if let Ok(g) = m.try_lock() { println!("{}", g.kind()); }
    if let Ok(g) = w.try_read() { println!("{}", g.kind()); }
    if let Ok(g) = w.try_write() { println!("{}", g.kind()); }
    {
        let l: Vec<Box<dyn Obj + '_>> = vec![Box::new(m.lock().unwrap()), Box::new(w.read().unwrap()), Box::new(c.borrow())];
        for o in &l { println!("{} {}", o.who(), o.both()); }
    }
    { let o: Rc<dyn Obj + '_> = Rc::new(c.borrow_mut()); println!("{} {}", o.who(), o.both()); }
    println!("{}", W(c.borrow()).of()); println!("{}", W(c.borrow_mut()).of());
    println!("{}", W::from(c.borrow()).0); println!("{}", W::from(c.borrow_mut()).0);println!("{}", W::<i32>::from(m.lock().unwrap()).0);
    { let mut g = c.borrow_mut(); let o: &mut dyn Add = &mut *g; o.add(); println!("{}", o.told()); }
    { let mut g = c.borrow_mut(); let o: &mut dyn Add = &mut g; o.add(); println!("{}", o.told()); }
    { let o: Box<dyn Add + '_> = Box::new(m.lock().unwrap()); println!("{}", o.told()); println!("{}", m.try_lock().is_err()); }
    println!("{:?} {}", m.try_lock().is_ok(), *c.borrow());
    { let o: Box<dyn Display + '_> = Box::new(c.borrow()); println!("{o:>4}"); println!("{}", c.try_borrow_mut().is_err()); }
    println!("{}", c.try_borrow_mut().is_ok());
    let x: W<i32> = c.borrow_mut().into(); println!("{}", x.0);
    println!("{} {}", through(&c), through(&m));
    println!("{}", Kind::kind(&c.borrow_mut()));
    println!("{}", <i32 as Kind>::kind(&c.borrow_mut()));
    let f = |g: &RefMut<i32>| g.kind(); println!("{}", f(&c.borrow_mut()));
}
