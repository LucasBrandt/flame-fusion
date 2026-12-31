use std::ops::*;
#[derive(Clone)]
struct W<T> {
    t: T,
    len: u8,
}
trait Q {
    fn add(&mut self, _: i32) -> String;
}
impl Q for i32 {
    fn add(&mut self, _: i32) -> String {
        "Q0.add i32".to_string()
    }
}
impl Q for u8 {
    fn add(&mut self, _: i32) -> String {
        "Q0.add u8".to_string()
    }
}
trait R {
    fn add(&self, _: i32) -> String;
}
impl R for i32 {
    fn add(&self, _: i32) -> String {
        "Q3.add i32".to_string()
    }
}
impl R for u8 {
    fn add(&self, _: i32) -> String {
        "Q3.add u8".to_string()
    }
}
fn f16() {
    fn g() -> impl Fn() -> W<i32> {
        || W { t: 1, len: 1 }
    }
    let mut t = g();
    {
        let mut y = Clone::clone(&t().t);
        println!("{:?}", y.add(5));
    }
}
fn main() {
    f16();
}
