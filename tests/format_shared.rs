// All arguments are worked out before the first is printed, also if they share something.
use std::cell::*; use std::rc::Rc; use std::sync::atomic::*;
thread_local!(static T: Cell<i32> = Cell::new(0));
struct G; impl std::fmt::Display for G { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "g{}", T.with(|t| t.get())) } }
fn next() -> i32 { T.with(|t| { t.set(t.get() + 1); t.get() }) }
#[derive(Debug)] struct Node { v: Cell<i32>, kids: RefCell<Vec<Rc<Node>>> }
fn grow(n: &Rc<Node>) -> i32 { n.v.set(n.v.get() + 1); n.kids.borrow_mut().push(Rc::new(Node { v: Cell::new(9), kids: RefCell::new(vec![]) })); n.v.get() }
fn push(r: &Rc<RefCell<Vec<i32>>>) -> usize { r.borrow_mut().push(1); r.borrow().len() }
trait Sh: std::fmt::Debug { fn go(&self) -> i32; } impl Sh for Node { fn go(&self) -> i32 { self.v.set(100); 1 } }
fn main() {
    let r = Rc::new(RefCell::new(vec![])); let r2 = r.clone(); println!("{:?} {}", r, push(&r2)); println!("{r:?} {}", push(&r));
    let n = Rc::new(Node { v: Cell::new(1), kids: RefCell::new(vec![]) }); println!("{:?} {}", n, grow(&n)); println!("{n:?} {} {:?}", grow(&n), n.v);
    let v = vec![Cell::new(1), Cell::new(2)]; println!("{:?} {}", v, v[0].replace(7)); println!("{:?} {:?}", v[1], v[1].replace(8)); let b: Box<dyn Sh> = Box::new(Node { v: Cell::new(1), kids: RefCell::new(vec![]) }); println!("{:?} {}", b, b.go()); 
    println!("{} {}", G, next()); println!("{:?} {}", Some(&n.v), n.v.replace(3)); let q = &r; println!("{:?} {}", q, push(q)); println!("{:?} {}", (1, &r), push(&r));
}
