use std::borrow::Borrow;
trait Q {
    fn mk() -> Self;
    fn sh(&self) -> String;
}
#[derive(Clone)]
struct C<T>(T);
#[derive(Clone)]
struct P<T>(T);
impl<T> Borrow<T> for P<T> {
    fn borrow(&self) -> &T {
        &self.0
    }
}
impl Q for C<i32> {
    fn mk() -> Self {
        C(1)
    }
    fn sh(&self) -> String {
        "C".into()
    }
}
impl Q for u8 {
    fn mk() -> u8 {
        7
    }
    fn sh(&self) -> String {
        "u8".into()
    }
}
fn g<U: Q + Clone, T: Borrow<U>>(t: T) {
    println!("{} {} {}", std::any::type_name::<U>(), U::mk().sh(), t.borrow().sh());
}
fn a() {
    g(C(1i32));
}
fn b() {
    g(8u8);
}
fn c() {
    g::<u8, _>(8u8);
}
fn main() {
    a();
    b();
    c();
}
