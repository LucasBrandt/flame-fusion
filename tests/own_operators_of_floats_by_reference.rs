// No float has a `bitand`, nor has a reference to one: the trait of the program is asked.
use std::ops::*;
#[derive(Clone, Debug)]
struct L(i32);
impl Iterator for L {
    type Item = i32;
    fn next(&mut self) -> Option<i32> {
        None
    }
}
trait S {
    fn bitand(&self, _: i32) -> String {
        "S.bitand".into()
    }
    fn min(&self, _: i32) -> i32 {
        5
    }
    fn rev(&mut self) -> i32 {
        6
    }
}
impl S for f64 {}
impl S for L {}
impl S for f32 {}
fn a() {
    let t = 7.5f64;
    let y = &t;
    println!("{}", y.bitand(5));
    println!("{:?}", Some(&t).map(|y| y.bitand(5)));
    let z = &2.5f32;
    println!("{}", z.bitand(1));
    println!("{}", (&2.5).mul(2.0));
}
fn b() {
    fn g<T: S + Clone>(mut t: T) {
        println!("{:?}", Box::new(t.clone()).min(3));
        println!("{:?}", (&mut t).min(3));
        println!("{}", Box::new(t.clone()).rev());
        let r = &mut t;
        println!("{}", r.rev());
    }
    g(L(1));
    g(2.5);
}
fn main() {
    a();
    b();
}
