// A trait for types of std whose methods are called like something in the runtime.
use std::collections::*; use std::cell::*; use std::rc::Rc;
trait W { fn m(&self) -> usize; fn a(&self) -> usize { 7 } fn v(&self) -> usize { 8 } fn vs(&self) -> usize { 9 } fn iter_(&self) -> usize { 1 } fn ks(&self) -> usize { 10 } }
impl W for BTreeSet<i32> { fn m(&self) -> usize { self.len() } } impl W for BTreeMap<i32, i32> { fn m(&self) -> usize { self.len() } }
impl W for BinaryHeap<i32> { fn m(&self) -> usize { self.len() } } impl W for Cell<i32> { fn m(&self) -> usize { 2 } } impl W for RefCell<i32> { fn m(&self) -> usize { 2 } } impl W for Rc<i32> { fn m(&self) -> usize { 2 } }
impl W for std::time::Duration { fn m(&self) -> usize { 3 } }
fn sh<T: W>(x: &T) { println!("{} {} {} {} {}", x.m(), x.a(), x.v(), x.vs(), x.ks()); }
fn main() { let s: BTreeSet<i32> = [3, 1].into(); sh(&s); println!("{:?} {}", s, s == s.clone()); let s: BTreeMap<i32, i32> = [(3, 1), (1, 2)].into(); sh(&s); println!("{:?} {}", s, s == s.clone());
 let mut h: BinaryHeap<i32> = vec![1, 5, 2].into(); sh(&h); println!("{:?}", h.pop()); let c = Cell::new(5); sh(&c); c.set(6); println!("{}", c.get()); let c = RefCell::new(5); sh(&c); *c.borrow_mut() += 1; println!("{:?}", c); let r = Rc::new(4); sh(&r); println!("{}", *r + 1);
 let d = std::time::Duration::from_secs(3); sh(&d); println!("{:?}", d + d); }
