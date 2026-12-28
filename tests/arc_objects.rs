use std::sync::{Arc, Weak, Mutex, RwLock};
use std::collections::HashMap;
use std::rc::Rc;
trait Obs { fn id(&self) -> u32; fn hit(&self, by: &str) -> String { format!("{}<-{}", self.id(), by) } }
struct A(u32); impl Obs for A { fn id(&self) -> u32 { self.0 } }
impl<T: Obs + ?Sized> Obs for Arc<T> { fn id(&self) -> u32 { (**self).id() + 1000 } }
impl<T: Obs> Obs for Mutex<T> { fn id(&self) -> u32 { self.lock().unwrap().id() + 500 } }
struct Bus { subs: RwLock<Vec<Weak<dyn Obs + Send + Sync>>>, by: HashMap<Arc<str>, Arc<dyn Obs + Send + Sync>> }
fn gen<T: Obs + Clone>(x: T) -> u32 { x.clone().id() }
fn dynamic(x: &dyn Obs) -> u32 { x.id() }
struct List<T> { head: Option<Box<Cell<T>>> } struct Cell<T> { v: T, next: Option<Box<Cell<T>>> }
impl<T> List<T> { fn push(&mut self, v: T) { let next = self.head.take(); self.head = Some(Box::new(Cell { v, next })); } fn rev(&mut self) { let mut prev = None; let mut cur = self.head.take(); while let Some(mut c) = cur { cur = c.next.take(); c.next = prev; prev = Some(c); } self.head = prev; } fn iter(&self) -> It<'_, T> { It(self.head.as_deref()) } }
struct It<'a, T>(Option<&'a Cell<T>>); impl<'a, T> Iterator for It<'a, T> { type Item = &'a T; fn next(&mut self) -> Option<&'a T> { self.0.map(|c| { self.0 = c.next.as_deref(); &c.v }) } }
fn main() {
    let a: Arc<dyn Obs + Send + Sync> = Arc::new(A(1));
    let m = Arc::new(Mutex::new(A(2)));
    let bus = Bus { subs: RwLock::new(vec![Arc::downgrade(&a), Arc::downgrade(&m) as Weak<dyn Obs + Send + Sync>]), by: HashMap::from([(Arc::from("a"), a.clone()), (Arc::from("m"), m.clone() as _)]) };
    for s in bus.subs.read().unwrap().iter() { if let Some(o) = s.upgrade() { println!("{} {} {}", o.id(), o.as_ref().id(), o.hit("x")); } }
    println!("{} {}", bus.by["a"].id(), (*bus.by["m"]).id());
    println!("{} {} {}", gen(a.clone()), gen(m.clone()), gen(Arc::new(m.clone())));
    println!("{} {} {}", dynamic(&a), dynamic(&*a), dynamic(&m));
    println!("{}", Arc::strong_count(&a));
    let mut l = List { head: None }; for i in 0..4 { l.push(i.to_string()); } l.rev(); l.push("z".into());
    println!("{:?}", l.iter().map(|s| s.as_str()).collect::<Vec<_>>());
    let t: (Box<dyn Fn(i32) -> i32>, Rc<dyn Fn(i32) -> i32>) = (Box::new(|x| x + 1), Rc::new(|x| x * 2));
    let v: Vec<&dyn Fn(i32) -> i32> = vec![&t.0, &*t.1];
    println!("{}", v.iter().fold(3, |x, f| f(x)));
}
