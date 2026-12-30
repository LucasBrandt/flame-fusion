use std::cell::RefCell;
fn main() {
  let cell = RefCell::new(5); println!("{:?} {}", cell, cell.borrow_mut()); println!("{:?} {:?}", cell, cell.borrow());
 let v = RefCell::new(vec![1]); println!("{:?} {:?}", v, v.borrow_mut()); println!("{:?} {:?}", v.borrow_mut(), v);
 let g = v.borrow_mut(); println!("{:?} {:?}", v, v.try_borrow().is_err()); drop(g);
 println!("{:?} {}", v, v.borrow_mut().len()); let s = format!("{:?} {:?}", v, v.borrow_mut()); println!("{s}"); 
 let m = std::sync::Mutex::new(1); println!("{:?} {}", m, m.lock().unwrap()); println!("{} {:?}", m.lock().unwrap(), m); }
