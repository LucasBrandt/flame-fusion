// A clone of a closure has its own of everything the closure owns: cells, and what says so when it is cloned.
use std::{cell::{Cell, RefCell}, panic, rc::Rc};
struct Told(i32);
impl Clone for Told { fn clone(&self) -> Told { println!("clone {}", self.0); if self.0 == 9 { panic!("no") } Told(self.0 + 10) } }
struct D(i32);
impl Clone for D { fn clone(&self) -> D { D(self.0 + 100) } }
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
struct Two { a: D, n: i32, b: D }
fn main() {
    let (c, r, shared) = (Cell::new(1), RefCell::new(vec![1]), Rc::new(Cell::new(1)));
    let f = move || { c.set(c.get() + 1); r.borrow_mut().push(c.get()); shared.set(shared.get() + 1); (c.get(), r.borrow().len(), shared.get()) };
    let g = f.clone();
    println!("{:?} {:?} {:?} {:?}", f(), f(), g(), f.clone()());
    let told = Told(1);
    let f = move || told.0;
    println!("{} {}", f.clone()(), f.clone().clone()());
    let n = Cell::new(5);
    let f = || { n.set(n.get() + 1); n.get() };
    let g = f.clone();
    println!("{} {}", f(), g());
    panic::set_hook(Box::new(|_| {}));
    let far = D(7);
    let (lent, two, rc, bad) = (&far, Two { a: D(1), n: 3, b: D(2) }, D(3), Told(9));
    let f = move || lent.0 + two.a.0 + two.b.0 + two.n + rc.0 + bad.0;
    let f = move || { let _all = (&lent, &two.a, &two.b, two.n, &rc, &bad); f() };
    println!("{}", panic::catch_unwind(panic::AssertUnwindSafe(|| f.clone())).is_err());
    println!("end {}", f());
}
