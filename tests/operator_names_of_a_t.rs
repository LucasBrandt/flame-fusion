use std::ops::*;
trait Q {
    fn add(&self, n: i32) -> String {
        format!("Q.add {n}")
    }
    fn shl(&mut self, n: i32) -> String {
        format!("Q.shl {n}")
    }
    fn neg(&self) -> String {
        "Q.neg".into()
    }
    fn bitand(self, n: i32) -> String
    where
        Self: Sized,
    {
        format!("Q.bitand {n}")
    }
}
impl Q for i32 {}
impl Q for f64 {}
impl Q for bool {}
impl Q for u8 {}
fn a() {
    fn g<T: Q>(t: &T) {
        println!("{} {}", t.add(1), t.neg());
        let r = &t;
        println!("{}", r.add(2));
    }
    g(&3);
    g(&2.5);
    g(&true);
    g(&7u8);
}
fn b() {
    fn g<T: Q + Copy>(mut t: T) {
        println!("{}", t.shl(1));
        let r = &mut t;
        println!("{} {} {}", r.shl(2), r.add(3), r.neg());
        println!("{}", t.bitand(4));
        let b = Box::new(t);
        println!("{} {}", b.add(5), b.bitand(6));
    }
    g(3);
    g(true);
    g(7u8);
}
fn c() {
    let r = &mut 3;
    println!("{}", r.shl(1));
    let t = 4i32;
    println!("{}", (&t).shl(2));
    println!("{}", t.add(3));
    let r = &true;
    println!("{}", r.bitand(true));
}
fn d() {
    fn g<T: Q + ?Sized>(t: &T, m: &mut T) {
        println!("{} {}", t.add(1), m.shl(1));
    }
    let mut x = 5;
    g(&3, &mut x);
    let d: &mut dyn Q = &mut x;
    println!("{}", d.shl(4));
}
fn main() {
    a();
    b();
    c();
    d();
}
