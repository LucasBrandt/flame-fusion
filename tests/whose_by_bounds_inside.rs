use std::cell::*;
use std::ops::*;
use std::rc::Rc;
type S = String;
trait R {
    fn go(&self) -> S {
        format!("R.go {}", std::any::type_name::<Self>())
    }
    fn clone(&self) -> S {
        format!("R.clone {}", std::any::type_name::<Self>())
    }
    fn last(self) -> S
    where
        Self: Sized,
    {
        format!("R.last {}", std::any::type_name::<Self>())
    }
    fn max(&self, _: i32) -> S {
        format!("R.max {}", std::any::type_name::<Self>())
    }
    fn nth(&self, _: usize) -> S {
        format!("R.nth {}", std::any::type_name::<Self>())
    }
    fn name(&self) -> S {
        format!("R.name {}", std::any::type_name::<Self>())
    }
    fn first(&self) -> S {
        format!("R.first {}", std::any::type_name::<Self>())
    }
    fn chars(&self) -> S {
        format!("R.chars {}", std::any::type_name::<Self>())
    }
}
trait V {
    fn go(&self) -> S {
        format!("V.go {}", std::any::type_name::<Self>())
    }
    fn last(self) -> S
    where
        Self: Sized,
    {
        format!("V.last {}", std::any::type_name::<Self>())
    }
    fn max(&mut self, _: i32) -> S {
        format!("V.max {}", std::any::type_name::<Self>())
    }
    fn nth(&self, _: usize) -> S {
        format!("V.nth {}", std::any::type_name::<Self>())
    }
    fn name(&self) -> S {
        format!("V.name {}", std::any::type_name::<Self>())
    }
    fn first(&self) -> S {
        format!("V.first {}", std::any::type_name::<Self>())
    }
    fn chars(&self) -> S {
        format!("V.chars {}", std::any::type_name::<Self>())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct A(i32);
#[derive(Clone, Copy, Debug)]
struct P<T>(T);
impl<T> Deref for P<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
#[derive(Clone, Copy, Debug)]
struct C<T>(T);
macro_rules! im { ($($t:ty)*) => { $(impl V for $t { } impl R for $t { })* } }
im!((A, i32) A P<A> P<i32> P<&'static str> P<Box<A>> i32 bool String &'static str &'static A Box<A> Vec<A> Rc<A> P<f64> f64 C<i32> Box<C<i32>> Range<i32>);
trait H {
    type X;
    fn x(&self) -> Self::X;
    fn xr(&self) -> &Self::X;
}
impl<T: Clone> H for Option<T> {
    type X = T;
    fn x(&self) -> T {
        Clone::clone(self.as_ref().unwrap())
    }
    fn xr(&self) -> &T {
        self.as_ref().unwrap()
    }
}
fn same<T>(t: &T) -> &T {
    t
}
fn a<T: V + Clone>(v: Vec<T>) {
    println!("{}", v.first().unwrap().go());
    println!("{}", v.last().unwrap().go());
    println!("{}", v.len());
    println!("{}", v.clone().len());
    println!("{}", v.iter().max_by_key(|_| 1).unwrap().go());
}
fn b<T: V + Clone>(v: Box<T>) {
    println!("{}", v.clone().go());
    println!("{}", v.go());
    println!("{}", v.name());
    println!("{}", v.as_ref().go());
    println!("{}", v.nth(1));
}
fn c<T: V + Clone>(v: Option<T>) {
    println!("{}", v.clone().map(|x| x.go()).unwrap());
    println!("{}", v.unwrap().go());
}
fn d<T: V + Clone>(v: P<T>) {
    println!("{}", v.go());
    println!("{}", v.name());
    println!("{}", v.clone().first());
    println!("{}", v.nth(0));
    println!("{}", (&v).go());
}
fn e<T: V + Clone>(v: &T) {
    println!("{}", v.go());
    println!("{}", (&v).go());
    println!("{}", v.clone().last());
    println!("{}", (&&v).name());
}
fn f<T: Clone + std::fmt::Debug>(v: P<T>) {
    println!("{:?}", v.clone());
    let r = &v;
    println!("{:?}", r.clone());
    println!("{:?}", v.deref());
}
fn g<T: V + Clone>(v: Rc<T>) {
    println!("{}", v.go());
    println!("{}", v.clone().go());
    println!("{}", v.nth(1));
}
fn main() {
    println!("a");
    a(vec![A(1)]);
    a(vec!["x"]);
    a(vec![1]);
    println!("b");
    b(Box::new(A(1)));
    b(Box::new(C(1)));
    b(Box::new(1));
    println!("c");
    c(Some(A(1)));
    c(Some(1));
    println!("d");
    d(P(1));
    d(P(A(1)));
    d(P("x"));
    d(P(Box::new(A(1))));
    println!("e");
    e(&1);
    e(&A(1));
    e(&"x");
    e(&Box::new(A(1)));
    println!("f");
    f(P(1));
    f(P("x"));
    println!("g");
    g(Rc::new(A(1)));
    g(Rc::new(1));
}
