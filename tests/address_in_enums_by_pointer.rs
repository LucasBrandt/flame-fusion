use std::cell::{Cell, UnsafeCell};
type E = Option<(Cell<u32>, UnsafeCell<String>)>;
fn make(n: u32, s: &str) -> E { Some((Cell::new(n), UnsafeCell::new(s.to_string()))) }
fn parts(e: *mut E) -> (*mut u32, *mut String) { match unsafe { &*e } { Some((c, s)) => (c.as_ptr(), s.get()), None => panic!() } }
fn main() {
    let u = UnsafeCell::new(make(1, "a"));
    let (q, s) = parts(u.get());
    unsafe {
        *u.get() = make(2, "bb");
        println!("{} {}", *q, *s);
        u.get().write(make(3, "ccc"));
        println!("{} {}", *q, *s);
        std::ptr::write(u.get(), make(4, "d"));
        println!("{} {}", *q, *s);
        let r = u.get();
        *r = make(5, "e");
        println!("{} {}", *q, *s);
        drop(r.replace(make(6, "f")));
        println!("{} {}", *q, *s);
        let mut o = make(7, "g");
        r.swap(&mut o);
        println!("{} {} {}", *q, *s, o.is_some());
        let m = std::mem::ManuallyDrop::new(make(8, "h")); drop(r.read()); std::ptr::copy_nonoverlapping(&*m as *const E, r, 1);
        println!("{}", *q);
    }
}
