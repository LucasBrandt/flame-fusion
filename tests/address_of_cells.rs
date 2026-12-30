use std::cell::*;
use std::sync::atomic::*;
use std::sync::*;
fn main() {
    let x = Mutex::new(5);
    let p = &raw const x;
    println!("{:?}", unsafe { (*p).lock() });
    let x = RwLock::new(5);
    let p = &raw const x;
    println!("{:?}", unsafe { *(*p).read().unwrap() });
    let x = OnceCell::new();
    let p = &raw const x;
    unsafe {
        (*p).set(3).unwrap();
    }
    println!("{:?}", x);
    let x = Cell::new(1);
    let p = &raw const x;
    unsafe {
        (*p).set(3);
    }
    println!("{:?}", x);
    let x = AtomicI32::new(1);
    let p = &raw const x;
    unsafe {
        (*p).fetch_add(3, Ordering::SeqCst);
    }
    println!("{:?}", x);
    struct S {
        c: RefCell<Vec<i32>>,
        d: RefCell<i32>,
    }
    let s = S {
        c: RefCell::new(vec![1]),
        d: RefCell::new(1),
    };
    let p = &raw const s;
    unsafe {
        (*p).c.borrow_mut().push(2);
        *(*p).d.borrow_mut() += 1;
    }
    println!("{:?} {:?}", s.c, s.d);
    let s = &raw const s.d;
    unsafe {
        *(*s).borrow_mut() += 1;
        println!("{:?}", &*s);
    }
    let r = RefCell::new(vec![1]);
    let p: *const RefCell<Vec<i32>> = &r;
    unsafe {
        (*p).borrow_mut().push(2);
        println!("{:?}", (*p).borrow());
    }
}
