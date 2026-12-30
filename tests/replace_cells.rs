// mem::replace, swap and take of Cells, locks and atomics, which are objects to Ruby and not cells for what is in them.
use std::cell::{Cell, OnceCell, RefCell};
use std::mem::{replace, swap, take};
use std::sync::{
    atomic::{AtomicI32, Ordering},
    Mutex,
};
#[derive(Debug, Default)]
struct S {
    c: Cell<i32>,
    r: RefCell<i32>,
    m: Mutex<i32>,
    a: AtomicI32,
    o: OnceCell<i32>,
}
fn put<T>(x: &mut T, y: T) -> T {
    replace(x, y)
}
fn main() {
    let mut s = S::default();
    s.c.set(1);
    *s.r.borrow_mut() = 2;
    *s.m.lock().unwrap() = 3;
    s.a.store(4, Ordering::SeqCst);
    s.o.set(5).unwrap();
    println!("{:?} {:?}", replace(&mut s.c, Cell::new(10)), s);
    println!("{:?} {:?}", replace(&mut s.r, RefCell::new(20)), s);
    println!("{:?} {:?}", replace(&mut s.m, Mutex::new(30)), s);
    println!("{:?} {:?}", replace(&mut s.a, AtomicI32::new(40)), s);
    println!("{:?} {:?}", replace(&mut s.o, OnceCell::new()), s);
    println!("{:?} {:?}", take(&mut s.c), take(&mut s.r));
    println!("{:?}", s);
    let mut t = S::default();
    swap(&mut s.m, &mut t.m);
    swap(&mut s.a, &mut t.a);
    println!("{:?} {:?}", s, t);
    swap(&mut s, &mut t);
    println!("{:?} {:?}", s, t);
    let mut v = vec![Cell::new(1), Cell::new(2)];
    println!("{:?} {:?}", replace(&mut v[1], Cell::new(7)), v);
    v.swap(0, 1);
    let (a, b) = v.split_at_mut(1);
    swap(&mut a[0], &mut b[0]);
    println!("{:?}", v);
    println!("{:?} {:?}", put(&mut v[0], Cell::new(70)), v);
    println!("{:?} {:?}", put(&mut s.a, AtomicI32::new(70)), s.a);
    let mut c = Cell::new(3);
    let mut f = move |n| replace(&mut c, Cell::new(n));
    println!("{:?} {:?} {:?}", f(4), f(5), f(6));
    let mut c = Cell::new(3);
    let r = &mut c;
    let old = replace(r, Cell::new(8));
    println!("{:?} {:?}", old, c);
    *(&mut c) = Cell::new(9);
    println!("{:?}", c.get());
    let mut c = vec![RefCell::new(vec![1])];
    let old = take(&mut c[0]);
    println!("{:?} {:?}", old, c);
    for x in c.iter_mut() {
        *x = RefCell::new(vec![2]);
        let o = replace(x, RefCell::new(vec![3]));
        println!("{:?}", o);
    }
    println!("{:?}", c);
}
