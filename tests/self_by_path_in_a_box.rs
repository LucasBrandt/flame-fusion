use std::ops::Deref;
use std::rc::Rc;
#[derive(Clone)]
struct P<T>(T);
impl<T> Deref for P<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
trait V {
    fn go(&self) -> &'static str {
        "V"
    }
    fn set(&mut self) {}
}
impl V for i32 {
    fn set(&mut self) {
        *self += 1;
    }
}
impl V for f64 {}
impl V for &'static str {}
fn a() {
    println!("{}", <f64 as V>::go(&Box::new(1.5)));
    println!("{}", f64::go(&Box::new(1.5)));
}
fn b() {
    let mut b = Box::new(1);
    i32::set(&mut b);
    println!("{}", b);
    println!("{}", i32::go(&b));
}
fn c() {
    println!("{}", <i32 as V>::go(&P(Box::new(1))));
    println!("{}", <&'static str as V>::go(&Box::new("a")));
}
fn d() {
    fn g<T: V>(t: T) {
        println!("{}", T::go(&Box::new(t)));
    }
    g(1);
    g(1.5);
    g("a");
}
fn main() {
    a();
    b();
    c();
    d();
}
