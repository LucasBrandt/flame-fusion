use std::ops::*;
use std::rc::Rc;
#[derive(Clone, Debug)]
struct A(u8);
#[derive(Clone, Debug)]
struct P<T>(T);
impl<T> Deref for P<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
trait Q {
    fn as_ref(&self) -> &'static str {
        "Q.as_ref"
    }
    fn borrow(&self) -> &'static str {
        "Q.borrow"
    }
    fn deref(&self) -> &'static str {
        "Q.deref"
    }
}
trait R {
    fn as_ref(&self) -> &'static str {
        "R.as_ref"
    }
}
trait S: Q {}
trait N {
    fn index(&self, _: usize) -> &'static str {
        "N.index"
    }
    fn get(&self, _: usize) -> &'static str {
        "N.get"
    }
}
macro_rules! im { ($($t:ty)*) => { $(impl Q for $t {} impl R for $t {} impl S for $t {} impl N for $t {})* } }
im!(Box<A> Rc<A> A P<A> bool u8 &'static str Vec<A> i32);
fn a<T: Q + Clone>(t: &[T]) {
    println!("{:?}", (if true { t[0].clone() } else { t[0].clone() }).as_ref());
    println!("{:?}", t[0].as_ref());
    println!("{:?}", (*P(t[0].clone())).as_ref());
    println!("{:?}", P(t[0].clone()).as_ref());
    println!("{:?}", [t[0].clone(), t[0].clone()].iter().rev().cloned().next().unwrap().as_ref());
    println!("{:?}", t[0].borrow());
}
fn b<T: Deref>(t: T)
where
    T::Target: S + Sized,
{
    println!("{:?}", t.as_ref());
    println!("{:?}", (*t).as_ref());
    println!("{:?}", (&*t).as_ref());
    println!("{:?}", (&&t).as_ref());
    println!("{:?}", (&t).borrow());
}
fn c<T: S + Clone>(t: T) {
    fn inner<U: S>(u: U) {
        println!("{:?}", u.as_ref());
    }
    inner(t.clone());
    inner(P(t.clone()).0);
    println!("{:?}", Some(&t).map(|y| y.borrow()));
    let z = Some(t.clone()).unwrap();
    println!("{:?}", z.as_ref());
}
fn d<T: Q + N>(t: Box<T>) {
    println!("{:?}", t.as_ref().as_ref());
    println!("{:?}", (*t).as_ref());
    println!("{:?}", (*(&t)).index(0));
    println!("{:?}", t.get(0));
}
fn main() {
    a(&[Box::new(A(1))]);
    a(&[Rc::new(A(1))]);
    a(&[A(1)]);
    a(&[true]);
    b(P(Box::new(A(1))));
    b(P(P(A(1))));
    b(Box::new(A(1)));
    b(Box::new(Rc::new(A(1))));
    c(Box::new(A(1)));
    c(Rc::new(A(1)));
    c(7u8);
    c("x");
    d(Box::new("t"));
    d(Box::new(Rc::new(A(1))));
    d(Box::new(7i32));
}
