use std::cell::{Cell, RefCell, LazyCell, OnceCell}; use std::sync::{Mutex, RwLock}; use std::mem::ManuallyDrop; use std::pin::Pin; use std::rc::Rc;
fn main() {
    let c = RefCell::new(Box::new(Some(3u8)));
    if let Some(x) = c.borrow_mut().as_mut().as_mut() { *x += 1 } println!("{:?} {:?}", c, c.borrow().as_ref().as_ref().map(|x| x + 1));
    let c = RefCell::new(Some(3u8)); if let Some(x) = c.borrow_mut().as_mut() { *x += 1 } println!("{:?} {:?}", c, c.borrow().as_ref().map(|x| x + 1));
    let c = RefCell::new(Rc::new(Some(3u8))); println!("{:?} {:?}", c.borrow().as_ref().is_some(), c.borrow().as_ref().as_ref().map(|x| x + 1));
    let c = Mutex::new(Box::new(3u8)); *c.lock().unwrap().as_mut() += 1; println!("{:?}", c.lock().unwrap());
    let c = Mutex::new(Box::pin(Some(3u8))); c.lock().unwrap().as_mut().set(Some(5)); println!("{:?}", c.lock().unwrap()); println!("{}", c.lock().unwrap().as_ref().is_some()); c.lock().unwrap().as_mut().take(); println!("{:?}", c.lock().unwrap());
    let c = RwLock::new(Box::new(vec![1])); c.write().unwrap().as_mut().push(2); println!("{:?} {}", c.read().unwrap(), c.read().unwrap().as_ref().len());
    let mut m = ManuallyDrop::new(Box::pin(Some(4u8))); m.as_mut().set(None); println!("{:?}", *m); let r = unsafe { m.as_mut().get_unchecked_mut() }; *r = Some(9); println!("{:?}", *m); unsafe { ManuallyDrop::drop(&mut m) };
    let mut m = ManuallyDrop::new(Box::new(Some(4u8))); if let Some(x) = m.as_mut().as_mut() { *x += 1 } println!("{:?}", *m); println!("{:?}", m.as_ref().as_ref().map(|x| x + 1)); unsafe { ManuallyDrop::drop(&mut m) };
    let l = LazyCell::new(|| Box::new(Some(4u8))); println!("{:?}", l.as_ref().as_ref().map(|x| x + 1));
    let mut o = Some(4u8); { let c = RefCell::new(Pin::new(&mut o)); c.borrow_mut().as_mut().set(Some(7)); println!("{:?}", c.borrow().as_ref().is_some()); } println!("{:?}", o);
}
