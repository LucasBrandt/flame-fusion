use std::rc::Rc;
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct A(i32);
trait Q {
    fn max(&self, _: i32) -> String {
        "Q.max".into()
    }
    fn neg(&mut self) -> i32 {
        3
    }
}
impl Q for A {}
impl Q for char {}
impl Q for bool {}
trait R {
    fn max(self, _: i32) -> String
    where
        Self: Sized,
    {
        "R.max".into()
    }
}
impl R for A {}
impl R for bool {}
impl R for char {}
fn a() {
    fn g<T: Q + Clone>(t: T) {
        println!("{:?}", Rc::new(t.clone()).max(3));
        for y in [Rc::new(t.clone())] {
            println!("{:?}", y.max(3));
        }
        println!("{:?}", Box::new(t.clone()).max(3));
    }
    g(A(1));
    g('c');
}
fn b() {
    fn g<T: R + Clone>(t: T) {
        println!("{:?}", Box::new(t.clone()).max(3));
        let b = Box::new(t.clone());
        println!("{:?}", b.max(3));
    }
    g(A(1));
    g('c');
}
fn c() {
    fn g<T: Q + Ord + Clone>(t: T) {
        let r = Rc::new(t.clone()).max(Rc::new(t.clone()));
        println!("{:?}", r.clone().min(r) == Rc::new(t.clone()));
    }
    g(true);
}
fn d() {
    fn g<T: E + Clone>(t: T) {
        println!("{} {} {}", Some(t.clone()).e(), vec![t.clone()].eq(1), Rc::new(t.clone()).eq(2));
        println!("{}", Box::new(t.clone()).eq(2));
        println!("{}", (t.clone(), 1).eq(5));
        println!("{}", vec![&t].eq(1));
    }
    g(A(1));
    g('c');
}
trait E {
    fn e(&self) -> i32 {
        5
    }
    fn eq(&self, _: i32) -> i32 {
        6
    }
}
impl E for A {}
impl E for char {}
impl<T> E for Option<T> {}
impl<T> E for Vec<T> {}
impl<T> E for (T, i32) {}
fn main() {
    a();
    b();
    c();
    d();
}
