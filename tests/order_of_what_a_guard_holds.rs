// A guard has no order and no equality of its own: `max` and the like are about what is in there.
use std::cell::RefCell;
use std::sync::{Mutex, RwLock};

fn main() {
    let c = RefCell::new(1u8);
    println!("{:?} {:?} {:?}", c.borrow().max(3), c.borrow().min(3), c.borrow().clamp(2, 4));
    println!("{:?}", c.borrow_mut().max(3));
    let m = Mutex::new(5);
    println!("{:?}", m.lock().unwrap().max(7));
    println!("{:?}", m.lock().unwrap().cmp(&7));
    println!("{:?}", RwLock::new(5).read().unwrap().max(7));
    let s = RefCell::new(String::from("a"));
    println!("{:?}", s.borrow().cmp(&String::from("b")));
    println!("{:?}", s.borrow().eq("a"));
    println!("{:?}", s.borrow().lt(&String::from("b")));
    let v = RefCell::new(vec![1, 2]);
    println!("{:?} {:?}", v.borrow().eq(&vec![1, 2]), v.borrow().partial_cmp(&vec![3]));
}
