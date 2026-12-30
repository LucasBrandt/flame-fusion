// A reference to a number goes into an Rc as it is, and still leads there.
use std::rc::Rc;
#[derive(Debug, Clone, Copy)] enum D { L }
trait W { fn w(&self) -> String; }
impl W for D { fn w(&self) -> String { format!("d{self:?}") } }
impl<T: W + ?Sized> W for &T { fn w(&self) -> String { format!("ref {}", (**self).w()) } }
fn main() {
    let d = D::L;
    let r = &d;
    println!("{}", r as *const D == &d);
    let b: Rc<dyn W + '_> = Rc::new(r);
    println!("{}", b.w());
    let b: Box<dyn W + '_> = Box::new(r);
    println!("{}", b.w());
    let n = 5; let q = Rc::new(&n); println!("{} {} {}", *q as *const i32 == &n, **q, Rc::strong_count(&q)); let q = std::sync::Arc::new((&n, 1)); println!("{}", q.0 as *const i32 == &n);
    let b: std::cell::RefCell<Box<dyn W + '_>> = std::cell::RefCell::new(Box::new(r));
    println!("{}", b.borrow().w());
}
