// Two strings that read the same are not in the same place, and what looks like a method of Rc is not one.
use std::rc::{Rc, Weak};

struct W;

impl W {
    fn strong_count(&self) -> i32 {
        -5
    }
    fn downgrade(&self) -> i32 {
        -7
    }
    fn ptr_eq(&self, n: i32) -> bool {
        n == 3
    }
}

fn round() -> bool {
    let a: Rc<str> = Rc::from("foo");
    let weak = Rc::downgrade(&a);
    let ptr = Weak::into_raw(weak.clone());
    let again = unsafe { Weak::from_raw(ptr) };
    weak.ptr_eq(&again)
}

fn main() {
    println!("{} {} {}", round(), round(), round());
    let (a, b): (Rc<str>, Rc<str>) = (Rc::from("foo"), Rc::from("foo"));
    println!("{} {}", Rc::as_ptr(&a) == Rc::as_ptr(&b), Rc::ptr_eq(&a, &b));
    println!("{} {}", a.as_ptr() == b.as_ptr(), unsafe { *a.as_ptr() });
    let w = Rc::new(W);
    println!("{} {} {}", w.strong_count(), w.downgrade(), w.ptr_eq(3));
}
