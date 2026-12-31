// Trait objects of guards, of references to guards, and of what the guards lead to; and guards in an Rc.
use std::cell::{Ref, RefCell, RefMut}; use std::rc::Rc; use std::fmt::{Debug, Display}; use std::any::Any;
trait Tr { fn n(&self) -> String; fn up(&mut self) {} }
impl Tr for &mut RefMut<'_, i32> { fn n(&self) -> String { format!("&mut RefMut {}", self) } fn up(&mut self) { ***self += 1; } }
impl Tr for &Ref<'_, i32> { fn n(&self) -> String { format!("&Ref {}", self) } }
impl Tr for Ref<'_, i32> { fn n(&self) -> String { format!("Ref {}", self) } }
impl Tr for RefMut<'_, String> { fn n(&self) -> String { format!("RefMut {}", self) } fn up(&mut self) { self.push('.'); } }
impl Tr for i32 { fn n(&self) -> String { format!("i32 {}", self) } fn up(&mut self) { *self += 1000; } }
impl Tr for &mut i32 { fn n(&self) -> String { format!("&mut i32 {}", self) } fn up(&mut self) { **self += 500; } }
impl Tr for String { fn n(&self) -> String { format!("String {}", self) } fn up(&mut self) { self.push('s'); } }
fn main() {
    let c = RefCell::new(1); let s = RefCell::new(String::from("s"));
    { let mut g = c.borrow_mut(); let mut b: Box<dyn Tr + '_> = Box::new(&mut g); b.up(); println!("{}", b.n()); }
    { let mut g = c.borrow_mut(); let mut b: Box<dyn Tr + '_> = Box::new(&mut *g); b.up(); println!("{}", b.n()); }
    { let mut g = c.borrow_mut(); let b: &mut dyn Tr = &mut *g; b.up(); println!("{}", b.n()); }
    { let mut g = c.borrow_mut(); let b: &mut dyn Tr = &mut &mut g; b.up(); println!("{}", b.n()); }
    { let g = c.borrow(); let b: Box<dyn Tr + '_> = Box::new(&g); println!("{}", b.n()); let d: &dyn Tr = &g; println!("{}", d.n()); let e: &dyn Tr = &*g; println!("{}", e.n()); let f: &dyn Tr = &&g; println!("{}", f.n()); }
    { let mut g = s.borrow_mut(); let b: &mut dyn Tr = &mut g; b.up(); println!("{}", b.n()); } { let mut g = s.borrow_mut(); let b: &mut dyn Tr = &mut *g; b.up(); println!("{}", b.n()); }
    { let mut b: Box<dyn Tr + '_> = Box::new(s.borrow_mut()); b.up(); println!("{}", b.n()); } println!("{:?}", s.try_borrow().is_ok());
    { let r = Rc::new(c.borrow_mut()); let q = r.clone(); drop(r); println!("{} {}", q, c.try_borrow().is_err()); } println!("{}", c.try_borrow().is_ok());
    { let r: Rc<dyn Debug + '_> = Rc::new(c.borrow_mut()); println!("{:?}", r); } println!("{}", c.try_borrow().is_ok());
    { let r: Box<dyn Display + '_> = Box::new(s.borrow()); println!("{r:>8}|{}", r.to_string().len()); } println!("{}", s.try_borrow_mut().is_ok());
    let lk: &'static RefCell<i32> = Box::leak(Box::new(RefCell::new(7))); { let a: Box<dyn Any> = Box::new(lk.borrow()); println!("{} {} {}", a.is::<Ref<'static, i32>>(), a.is::<RefMut<'static, i32>>(), a.downcast_ref::<Ref<'static, i32>>().unwrap()); } println!("{}", lk.try_borrow_mut().is_ok());
}
