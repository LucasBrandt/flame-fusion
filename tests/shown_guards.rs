use std::cell::{RefCell,Ref}; use std::fmt; use std::rc::Rc;
struct W { c: RefCell<Vec<i32>> , o: Option<Rc<W>>}
impl fmt::Debug for W { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.debug_struct("W").field("c", &self.c.borrow()).field("d", &self.c).field("m", &*self.c.borrow()).field("e", &self.c.borrow().iter().map(|x| x+1).collect::<Vec<_>>()).finish()?; 
 f.debug_tuple("T").field(&self.c.borrow()).finish()?; f.debug_list().entry(&self.c.borrow()).entries(self.c.borrow().iter()).finish()?; let r: Ref<Vec<i32>> = self.c.borrow(); f.debug_set().entry(&r).finish()?; f.debug_map().entry(&"k", &r).finish() } }
fn sh<T: fmt::Debug>(t: &T) { println!("{t:?}"); }
fn main() { let w = W { c: RefCell::new(vec![1, 2]), o: None }; println!("{w:?}"); sh(&w.c.borrow()); let r = w.c.borrow_mut(); sh(&r); sh(&w.c); }
