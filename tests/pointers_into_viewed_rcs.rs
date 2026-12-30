// What an Rc of a trait object has is in the same place for whoever has the Rc as something else.
use std::rc::Rc; use std::any::Any;
trait W { fn rc(self: Rc<Self>) -> String; fn w(&self) -> String; }
impl W for i64 { fn rc(self: Rc<Self>) -> String { let p = Rc::as_ptr(&self); format!("{} {} {}", self.w(), unsafe { *p }, &*self as *const i64 == p) } fn w(&self) -> String { format!("i{}", unsafe { *(self as *const i64) }) } }
impl W for Box<dyn W> { fn rc(self: Rc<Self>) -> String { let p = Rc::as_ptr(&self); format!("b {} {}", self.w(), unsafe { (*p).w() }) } fn w(&self) -> String { format!("b{} {}", (**self).w(), self as *const Self as usize % 8) } }
fn main() {
    let a: Rc<dyn W> = Rc::new(5i64);
    println!("{} {}", a.w(), a.clone().rc());
    let b: Rc<dyn W> = Rc::new(Box::new(6i64) as Box<dyn W>);
    println!("{} {}", b.w(), b.clone().rc());
    let c: Rc<dyn Any> = Rc::new(7i64);
    let d = c.clone().downcast::<i64>().ok().unwrap();
    let p = Rc::as_ptr(&d);
    println!("{} {}", unsafe { *p }, d.w());
    drop(c);
    let mut d = d;
    *Rc::get_mut(&mut d).unwrap() += 1;
    println!("{} {} {}", unsafe { *p }, d.w(), d.clone().rc());
    unsafe { *(Rc::as_ptr(&d) as *mut i64) = 11; }
    println!("{} {} {:?}", d, unsafe { *p }, d == Rc::new(11));
    let e: Rc<dyn W> = d; println!("{} {}", e.w(), e.rc());
}
#[allow(dead_code)]
fn more() {}
