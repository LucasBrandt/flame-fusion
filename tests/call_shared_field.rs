// Calling what a field holds in an Arc or an Rc.
use std::sync::Arc; use std::rc::Rc;
struct Map<S, F> { source: S, fun: Arc<F> }
trait Tree { type V; fn current(&self) -> Self::V; }
impl Tree for u8 { type V = u8; fn current(&self) -> u8 { *self } }
impl<S: Tree, O, F: Fn(S::V) -> O> Tree for Map<S, F> { type V = O; fn current(&self) -> O { (self.fun)(self.source.current()) } }
struct B { f: Rc<Box<dyn Fn(i32) -> i32>>, g: Box<dyn Fn(i32) -> i32> }
fn main() {
    let m = Map { source: 4u8, fun: Arc::new(|x: u8| format!("<{x}>")) };
    println!("{}", m.current());
    let b = B { f: Rc::new(Box::new(|x| x + 1)), g: Box::new(|x| x * 2) }; let r = &b; let rr = &r;
    println!("{} {} {}", (b.f)(1), (rr.f)(2), (rr.g)(3)); println!("{}", std::mem::size_of::<B>());
}
