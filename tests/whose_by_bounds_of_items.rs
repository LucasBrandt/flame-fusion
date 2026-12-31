use std::borrow::Borrow;
use std::cell::RefCell;
use std::rc::Rc;
#[derive(Clone, Debug, Default, PartialEq)]
struct A(i32);
impl A {
    fn get(&self) -> &'static str {
        "OWN"
    }
}
struct W<T> {
    t: T,
}
trait Q {
    fn get(&self) -> String {
        format!("Q {}", std::any::type_name::<Self>())
    }
}
trait R {
    fn get(self) -> String
    where
        Self: Sized,
    {
        "R".into()
    }
    fn is(&self) -> bool {
        true
    }
    fn clone(self) -> String
    where
        Self: Sized,
    {
        "R.clone".into()
    }
    fn iter(self) -> String
    where
        Self: Sized,
    {
        "R.iter".into()
    }
}
trait R2 {
    fn get(self) -> String
    where
        Self: Sized,
    {
        "R".into()
    }
}
impl R2 for A {}
impl R2 for String {}
macro_rules! im2 { ($($t:ty)*) => { $(impl P1 for $t {} impl P2 for $t {} impl P3 for $t {})* } }
macro_rules! im { ($($t:ty)*) => { $(impl Q for $t {} impl R for $t {})* } }
im!(A Box<A> String i32 [u8; 3] Vec<u8> Option<i32> Rc<A>);
trait H {
    type X: Q + Clone;
    fn x(&self) -> Self::X;
    fn xr(&self) -> &Self::X;
}
impl<T: Q + Clone> H for W<T> {
    type X = T;
    fn x(&self) -> T {
        self.t.clone()
    }
    fn xr(&self) -> &T {
        &self.t
    }
}
fn t1<T: Default + Clone + Q>() {
    let y = T::default();
    println!("{}", y.get());
    println!("{}", T::default().get());
    println!("{}", <T as Default>::default().clone().get());
    let z = {
        let z = std::iter::repeat(<T as Default>::default().clone()).next().unwrap();
        z
    }
    .clone();
    println!("{}", z.get());
    println!("{:?}", [&T::default()].iter().map(|y| y.get()).collect::<Vec<_>>());
    println!("{:?}", Some(RefCell::new(T::default().clone()).into_inner()).map(|y| y.get()));
    let d: T = Default::default();
    println!("{}", d.get());
    let c = Some(T::default()).unwrap_or_default();
    println!("{}", c.get());
}
fn a() {
    t1::<A>();
    t1::<Box<A>>();
    t1::<String>();
    t1::<i32>();
    t1::<Rc<A>>();
}
fn b() {
    fn g(t: impl H<X = impl Q + Clone>) {
        println!("{:?}", Some((1, t.x().clone()).1).map(|y| y.get()));
        println!("{:?}", t.x().get());
        println!("{:?}", [t.xr().clone(), t.xr().clone()].iter().rev().cloned().next().unwrap().get());
        let z = t.x().clone();
        println!("{}", z.get());
        println!("{}", t.xr().clone().get());
        println!("{}", Clone::clone(t.xr()).get());
        let l = vec![t.x()];
        println!("{}", l[0].get());
    }
    g(W { t: A(1) });
    g(W { t: Box::new(A(1)) });
    g(W { t: 1 });
    g(W { t: String::new() });
}
trait Y {
    fn who(&self) -> &'static str {
        "Y.who"
    }
    fn clone(self) -> String
    where
        Self: Sized,
    {
        "Y.clone".into()
    }
}
trait Z {
    fn who(self) -> &'static str
    where
        Self: Sized,
    {
        "Z.who"
    }
}
impl Y for String {}
impl Z for String {}
impl Y for A {}
fn c() {
    fn g(t: impl Y + Clone) {
        println!("{:?}", t.clone().who());
    }
    g(String::from("s"));
    g(A(1));
    fn g2<T: Y + Clone>(t: T) {
        let y = t.clone();
        println!("{}", y.len());
        println!("{}", y.who());
    }
    g2(String::from("s"));
    fn g3<T: Y + Clone>(t: T) {
        println!("{}", t.who());
        println!("{}", [t].iter().cloned().next().unwrap().who());
    }
    g3(String::from("s"));
}
trait P1 {
    fn it(&self) -> String {
        format!("P1 {}", std::any::type_name::<Self>())
    }
}
trait P2: P1 {}
trait P3 {
    fn it(self) -> String
    where
        Self: Sized,
    {
        "P3".into()
    }
}
im2!(A Box<A> String i32);
trait H2 {
    type X: P1 + Clone;
    fn x(&self) -> Self::X;
    fn xr(&self) -> &Self::X;
}
impl<T: P1 + Clone> H2 for W<T> {
    type X = T;
    fn x(&self) -> T {
        self.t.clone()
    }
    fn xr(&self) -> &T {
        &self.t
    }
}
fn h() {
    fn g(t: impl H2<X = impl P2 + P3>) {
        println!("{:?}", t.xr().clone().it());
        println!("{:?}", [t.xr().clone(), t.xr().clone()].iter().rev().cloned().next().unwrap().it());
        println!("{}", t.x().it());
    }
    g(W { t: A(1) });
    g(W { t: Box::new(A(1)) });
    g(W { t: 1 });
    fn g2<T: H2>(t: T)
    where
        T::X: P2 + P3,
    {
        println!("{:?}", t.xr().clone().it());
    }
    g2(W { t: A(1) });
    g2(W { t: String::new() });
}
fn d() {
    fn g<'a, T, U: Q + 'a>(t: &'a T)
    where
        &'a T: IntoIterator<Item = &'a U>,
    {
        for y in t {
            println!("{}", y.get());
            println!("{}", (&y).get());
            println!("{}", [&y].iter().map(|y| y.get()).collect::<String>());
            println!("{}", (|| (&y).get())());
        }
        let v = t.into_iter().map(|x| x.get()).collect::<Vec<_>>();
        println!("{:?}", v);
    }
    g(&vec![A(1)]);
    g(&vec![Box::new(A(1))]);
    g(&[String::new()]);
}
fn e() {
    fn g<U: Q, T: IntoIterator<Item = U>>(t: T) {
        for y in t {
            let z = &&y;
            println!("{}", z.get());
            println!("{}", y.get());
        }
    }
    g(Some([1u8, 2, 3]));
    g(vec![A(1)]);
    g([vec![1u8]]);
    g(Some(Rc::new(A(1))));
    g(Some(Some(3)));
    fn g2<U: Q, T: IntoIterator<Item = U>>(t: T) {
        println!("{:?}", t.into_iter().map(|x| x.get()).collect::<Vec<_>>());
    }
    g2([Box::new(A(1))]);
    g2(Some(A(1)));
    fn g3<U: Q>(t: impl Iterator<Item = U>) {
        for x in t {
            println!("{}", x.get());
        }
    }
    g3(vec![A(1)].into_iter());
}
fn f() {
    fn g<'a, T, U: Q + Clone + 'a>(t: &'a T)
    where
        &'a T: IntoIterator<Item = &'a U>,
    {
        for y in t {
            println!("{}", (|x: _| x)(y.clone()).get());
            let z = y.clone();
            println!("{}", z.get());
        }
    }
    g(&vec![Some(8i32)]);
    g(&vec![String::new()]);
    g(&vec![A(1)]);
}
fn main() {
    a();
    b();
    c();
    h();
    d();
    e();
    f();
}
