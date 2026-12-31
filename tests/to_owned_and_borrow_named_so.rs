use std::borrow::Borrow;
use std::fmt::Debug;
#[derive(Clone, Debug)]
struct A(i32);
trait Q {
    fn to_owned(&mut self) -> String {
        "Q.to_owned".into()
    }
    fn borrow(self) -> String
    where
        Self: Sized,
    {
        "Q.borrow".into()
    }
}
impl Q for A {}
impl Q for f64 {}
impl Q for &'static str {}
impl Q for i32 {}
trait R {
    fn to_owned(&self) -> String {
        "R.to_owned".into()
    }
}
impl R for A {}
impl R for &'static str {}
trait S {
    fn to_owned(self) -> String
    where
        Self: Sized,
    {
        "S.to_owned".into()
    }
}
impl S for A {}
impl S for i32 {}
fn a() {
    fn g<T: Q + Clone + Debug>(mut t: T) {
        println!("{:?} {:?}", t.to_owned(), t.clone().to_owned());
        println!("{:?}", (&t).to_owned());
        let r = &mut t;
        println!("{:?}", r.to_owned());
        println!("{:?}", vec![t.clone()][0].to_owned());
    }
    g(A(1));
    g("a");
    g(2.5);
    fn h<T: Q + Debug>(mut t: T) {
        println!("{:?}", t.to_owned());
        let r = &mut t;
        println!("{:?}", r.to_owned());
    }
    h(A(1));
    h("a");
}
fn b() {
    fn g<T: R + Clone>(mut t: T) {
        println!("{:?} {:?} {:?}", t.to_owned(), t.clone().to_owned(), (&t).to_owned());
        println!("{:?}", (&mut t).to_owned());
    }
    g(A(1));
    g("a");
    fn h<T: R>(mut t: T) {
        println!("{:?} {:?}", t.to_owned(), (&t).to_owned());
        println!("{:?}", (&mut t).to_owned());
    }
    h(A(1));
    h("a");
}
fn c() {
    fn g<T: S + Clone + Debug>(t: T) {
        println!("{:?} {:?}", (&t).to_owned(), t.clone().to_owned());
    }
    g(A(1));
    g(3);
}
fn d() {
    let y = &3.5;
    println!("{:?}", y.borrow() as &f64);
    println!("{:?}", Some(Some(3.5).iter().next().unwrap()).map(|y| y.borrow() as &f64));
    let z = 4;
    println!("{:?} {:?}", z.borrow(), (&z).borrow() as &i32);
    println!("{:?}", (&A(1)).borrow() as &A);
}
fn main() {
    a();
    b();
    c();
    d();
}
