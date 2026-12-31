use std::cell::*; use std::fmt::Debug;
trait Up { fn up(&mut self); fn put(&mut self, o: Self) where Self: Sized; fn see(&self) -> usize; }
impl Up for RefMut<'_, String> { fn up(&mut self) { self.push('a'); **self += "b"; } fn put(&mut self, o: Self) { *self = o; self.push('p'); } fn see(&self) -> usize { self.len() } }
impl Up for RefMut<'_, i32> { fn up(&mut self) { **self += 1; } fn put(&mut self, o: Self) { *self = o; **self += 10; } fn see(&self) -> usize { **self as usize } }
#[derive(Debug, Clone, Copy)] enum E { A, B } impl Up for E { fn up(&mut self) { *self = E::B; } fn put(&mut self, o: E) { *self = o; } fn see(&self) -> usize { *self as usize } }
impl Up for u8 { fn up(&mut self) { *self += 1; } fn put(&mut self, o: u8) { *self = o; } fn see(&self) -> usize { *self as usize } }
fn g<T: Up>(mut t: T, o: T) { t.up(); println!("{}", t.see()); t.put(o); println!("{}", t.see()); h(&mut t); } fn h<T: Up>(t: &mut T) { t.up(); println!("{}", t.see()); } fn d(t: &mut dyn UpD) { t.upd(); }
trait UpD { fn upd(&mut self); } impl UpD for RefMut<'_, String> { fn upd(&mut self) { self.push('d'); } } impl UpD for E { fn upd(&mut self) { *self = E::A; } } impl UpD for RefMut<'_, i32> { fn upd(&mut self) { **self *= 2; } }
fn main() { let (a, b) = (RefCell::new("x".to_string()), RefCell::new("yy".to_string())); g(a.borrow_mut(), b.borrow_mut()); println!("{:?} {:?}", a, b); let (a, b) = (RefCell::new(1), RefCell::new(2)); g(a.borrow_mut(), b.borrow_mut()); println!("{:?} {:?}", a, b); g(E::A, E::A); g(1u8, 5);
 { let mut x = a.borrow_mut(); x.up(); x.put(b.borrow_mut()); d(&mut x); let mut l = vec![x]; l[0].up(); for i in &mut l { i.up(); d(i); } let mut bx: Box<dyn UpD + '_> = Box::new(l.pop().unwrap()); bx.upd(); } println!("{:?} {:?}", a, b); let mut e = E::A; e.up(); d(&mut e); println!("{:?}", e); let c = RefCell::new("q".to_string()); { let mut x = c.borrow_mut(); d(&mut x); let r: &mut dyn UpD = &mut x; r.upd(); Up::up(&mut x); } println!("{:?}", c); }
