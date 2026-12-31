use std::cell::RefCell;
use std::ops::*;
use std::rc::Rc;
fn a() {
    let mut k = 1i32;
    let y = &mut k;
    println!("{} {} {} {}", y.not(), y.neg(), y.add(2), y.shl(3));
    y.add_assign(3);
    y.shl_assign(1);
    println!("{}", y);
    let mut l = vec![1i32, 2];
    for x in l.iter_mut() {
        *x = x.not();
    }
    println!("{:?}", l);
}
fn b() {
    let mut k = Box::new(1i32);
    println!("{} {}", k.not(), k.add(3));
    let r = &mut k;
    println!("{} {} {}", r.not(), r.neg(), r.add(3));
    let r = &Box::new(4);
    println!("{}", r.neg());
    let k = Rc::new(true);
    println!("{} {}", k.not(), k.bitand(true));
    println!("{}", (&Rc::new(7u8)).shl(1));
}
fn c() {
    let k = RefCell::new(1i32);
    println!("{}", k.borrow_mut().not());
    println!("{}", k.borrow_mut().add(1));
    println!("{}", k.borrow().neg());
    let mut f = 2.5f64;
    let y = &mut f;
    println!("{} {}", y.mul(2.0), y.neg());
}
fn d() {
    let mut a = [1i32, 2, 3];
    let p = a.as_mut_ptr();
    unsafe {
        println!("{} {}", *p.add(2), *p.add(2).sub(1));
        *p.add(1) = 7;
    }
    println!("{:?}", a);
}
fn main() {
    a();
    b();
    c();
    d();
}
