#[derive(Clone)]
struct I0<T>(T);
impl<T> Index<usize> for I0<T> {
    type Output = T;
    fn index(&self, _: usize) -> &T {
        &self.0
    }
}
use std::borrow::Borrow;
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
fn a() {
    fn g() -> Box<impl V + Clone> {
        Box::new(P(A(7)))
    }
    let t = g();
    println!("{:?}", t.clone().go());
    println!("{:?}", Some(Ok::<_, i32>(t.clone()).unwrap()).map(|y| y.go()));
    println!("{:?}", (*t).clone().go());
    let y = {
        let z = [t.clone(), t.clone()].iter().rev().cloned().next().unwrap();
        z
    }
    .clone();
    println!("{:?}", y.name());
}
fn b<U: V + Clone, T: Index<usize, Output = U>>(t: T) {
    println!(
        "{:?}",
        Some({
            let y = t.index(0).clone();
            y
        })
        .map(|y| y.go())
    );
    println!(
        "{:?}",
        {
            let y = t.index(0).clone();
            y
        }
        .go()
    );
    println!("{:?}", t.index(0).go());
    println!("{:?}", t[0].clone().name());
    println!("{:?}", Some(t.index(0).clone()).map(|y| y.nth(0)));
    println!("{:?}", P(t[0].clone()).0.nth(0));
    let w = C(t.index(0).clone());
    println!("{:?}", w.0.nth(0));
}
fn c<U: V + Clone, T: Borrow<U>>(t: T) {
    let y = Some(t.borrow().clone()).unwrap();
    println!("{:?}", y.go());
    println!("{:?}", t.borrow().go());
    println!("{:?}", <T as Borrow<U>>::borrow(&t).nth(0));
    let z: &U = t.borrow();
    println!("{:?}", z.go());
}
fn main() {
    println!("a");
    a();
    println!("b");
    b(I0(A(1)));
    b(I0(P(A(1))));
    b(I0(&A(1)));
    b(I0(1));
    println!("c");
    c(A(1));
    c(1);
}
