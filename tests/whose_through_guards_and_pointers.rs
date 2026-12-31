use std::cell::RefCell;
use std::ops::*;
use std::rc::Rc;
#[derive(Clone, Debug, PartialEq, PartialOrd)]
struct A(i32);
#[derive(Clone, Debug)]
struct P<T>(T);
impl<T> Deref for P<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
impl<T> DerefMut for P<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}
trait Q {
    fn to_owned(&self) -> String {
        "Q.to_owned".into()
    }
    fn len(&self) -> i32 {
        77
    }
    fn max(self, _: i32) -> i32
    where
        Self: Sized,
    {
        80
    }
    fn min(&self, _: i32) -> i32 {
        81
    }
    fn into(&self) -> i32 {
        82
    }
    fn index(&self, _: usize) -> i32 {
        83
    }
    fn next(&self) -> i32 {
        84
    }
}
impl Q for A {}
impl Q for Vec<A> {}
impl Q for &'static str {}
impl Q for Rc<A> {}
impl Q for String {}
impl Q for Box<A> {
    fn into(&self) -> i32 {
        90
    }
    fn len(&self) -> i32 {
        91
    }
}
impl Q for i32 {}
fn a() {
    fn g<T: Clone + Q>(t: T) {
        println!("{:?}", RefCell::new(t.clone()).borrow().to_owned());
        let c = RefCell::new(t.clone());
        println!("{:?} {:?}", c.borrow().to_owned(), c.borrow().len());
        println!("{:?}", (|| P(t.clone()).0.to_owned())());
        println!("{}", t.to_owned());
    }
    g(A(1));
    g("a".to_string());
    g(vec![A(1)]);
    g(3);
}
fn b() {
    trait Z {
        fn z(&mut self);
    }
    impl<T: Q> Z for T {
        fn z(&mut self) {
            let t = self;
            println!("{:?}", [&t].iter().map(|y| y.len()).collect::<Vec<_>>());
            println!("{:?}", [&t].iter().map(|y| y.min(3)).collect::<Vec<_>>());
            let r = &t;
            println!("{:?}", r.len());
        }
    }
    vec![A(1)].z();
    "a".to_string().z();
    4.z();
    A(1).z();
}
fn c() {
    fn g<T: DerefMut>(mut t: T)
    where
        T::Target: Q,
    {
        println!("{:?}", Some(&mut t.deref()).map(|y| y.min(3)));
        println!("{:?}", Some(&t.deref()).map(|y| y.min(3)));
        println!("{:?}", Some(t.deref_mut()).map(|y| y.min(3)));
    }
    g(P(A(7)));
    g(P("a"));
    g(P(Rc::new(A(1))));
    g(P(3));
    fn h<T: Copy>(t: P<T>)
    where
        T: Q,
    {
        println!("{:?}", Some(&mut t.deref()).map(|y| y.max(3)));
    }
    h(P("a"));
    h(P(4));
}
fn d() {
    let t = 3u8;
    println!("{:?}", (|| P(t.clone()).add(5))());
    let mut p = P(3);
    println!("{} {} {}", p.add(1), p.neg(), (&p).sub(1));
    println!("{}", (&mut p).mul(2));
    println!("{}", P(true).not());
    println!("{:?}", P(&3).add(1));
    println!("{:?}", P(String::from("a")).0.add("b"));
    println!("{:?}", P(Rc::new(3)).add(4));
}
fn e() {
    fn g<T: Q + ?Sized>(t: &T) {
        if let Some(y) = Some(same(t)) {
            println!("{:?} {:?} {}", y.min(3), y.into(), y.index(0));
        }
        let y = same(&t);
        println!("{:?} {:?}", y.min(3), y.len());
    }
    fn same<T: ?Sized>(t: &T) -> &T {
        t
    }
    g("a".to_string().as_str().leak_());
    g(&A(1));
    g(&Rc::new(A(1)));
    g(&Box::new(A(1)));
    g(&vec![A(1)]);
}
trait Leak {
    fn leak_(&self) -> &'static &'static str;
}
impl Leak for str {
    fn leak_(&self) -> &'static &'static str {
        &"z"
    }
}
fn f() {
    fn g<U: Q + Clone, T: Deref<Target = U>>(t: T) {
        if let Some(y) = Some(same(&*t)) {
            println!("{:?}", y.into());
        }
        let y = &*t;
        println!("{} {}", y.into(), y.len());
    }
    fn same<T>(t: &T) -> &T {
        t
    }
    g(P(Box::new(A(1))));
    g(Box::new(Box::new(A(1))));
    g(P(A(1)));
    g(P(3));
}
fn main() {
    a();
    b();
    c();
    d();
    e();
    f();
}
