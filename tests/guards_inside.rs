// A guard that goes into a trait object, a closure, an iterator or a future is given back with that.
use std::cell::RefCell; use std::ops::Deref; use std::sync::Mutex; use std::fmt::Debug;
fn main() {
    let c = RefCell::new(1);
    { let b: Box<dyn Deref<Target = i32> + '_> = Box::new(c.borrow()); println!("{} {}", **b, c.try_borrow_mut().is_err()); }
    println!("{}", c.try_borrow_mut().is_ok());
    { let g = c.borrow_mut(); let f = move || *g + 1; println!("{} {}", f(), c.try_borrow().is_err()); }
    println!("{}", c.try_borrow().is_ok());
    let g = c.borrow_mut(); let f = move || drop(g); println!("{}", c.try_borrow().is_err()); f(); println!("{}", c.try_borrow().is_ok());
    let m = Mutex::new(5);
    { let l: Vec<Box<dyn Debug + '_>> = vec![Box::new(m.lock().unwrap())]; println!("{:?} {}", l, m.try_lock().is_err()); }
    println!("{}", m.try_lock().is_ok());
    let f = { let g = m.lock().unwrap(); let k = *g; move || k + 1 }; println!("{} {}", f(), m.try_lock().is_ok());
}
