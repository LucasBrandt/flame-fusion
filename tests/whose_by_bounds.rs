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
fn a<T: V + Clone>(t: T) {
    println!("{}", t.clone().go());
    println!("{}", V::go(&(if true { t.clone() } else { t.clone() })));
    println!("{}", [t.clone(), t.clone()].iter().rev().cloned().next().unwrap().last());
    println!("{}", (|| [t.clone()][0].clone())().last());
    let r = &t;
    println!("{}", (|x: &T| x.clone())(&r).name());
    println!("{}", RefCell::new(t.clone()).into_inner().nth(1));
    println!("{}", P(t.clone()).0.first());
    println!("{}", V::go(Some(&t).cloned().as_ref().unwrap()));
    println!(
        "{}",
        {
            let z = P(t.clone()).0;
            z
        }
        .clone()
        .max(3)
    );
}
fn b<T: V + Clone + Ord>(t: T) {
    println!("{}", t.clone().max(t.clone()).nth(0));
    println!("{}", Some(RefCell::new(t.clone().max(t.clone()).clone()).into_inner()).map(|y| y.nth(0)).unwrap());
    println!("{}", Ord::min(t.clone(), t.clone()).go());
    println!("{}", std::cmp::max(t.clone(), t.clone()).go());
}
fn c<U: V + Clone, T: H<X = U>>(t: T) {
    if let Some(y) = Some({
        let z = Some((*t.xr()).clone()).unwrap();
        z
    }) {
        println!("{}", y.nth(0));
    }
    println!(
        "{}",
        C({
            let z = H::x(&t);
            z
        }
        .clone())
        .0
        .go()
    );
    println!(
        "{}",
        Some(
            C({
                let z = H::x(&t);
                z
            }
            .clone())
            .0
        )
        .map(|y| y.go())
        .unwrap()
    );
    println!("{}", [H::x(&t).clone(), H::x(&t).clone()][1].name());
}
fn d(t: impl H<X = impl V>) {
    println!("{}", t.xr().go());
    println!("{}", t.x().go());
    if let Some(y) = Some(t.xr()) {
        println!("{}", y.name());
    }
}
fn e<T>(t: &T)
where
    T: H<X: V>,
{
    if let Some(y) = Some(t.xr()) {
        println!("{}", y.name());
    }
    println!("{}", t.xr().name());
    println!("{}", t.x().name());
    let z = t.xr();
    println!("{}", z.go());
}
fn f<U: V, T: Fn(i32) -> U>(t: T) {
    println!("{}", Some(t(1)).map(|mut y| y.max(3)).unwrap());
    println!("{}", t(1).go());
    let y = t(2);
    println!("{}", y.go());
    println!("{}", (t)(1).nth(1));
}
fn g<T: V + Clone>(t: P<&T>) {
    println!("{}", T::go(&(*same(&t))));
    println!("{}", T::go(&t));
    println!("{}", <T as V>::go(&t));
    println!("{}", V::go(*t));
}
fn h<T: V + Clone>(t: T) {
    println!("{}", <T as V>::go(&P(t.clone())));
    println!("{}", <T as V>::nth(&P(t.clone()), 0));
    println!("{}", T::name(&Box::new(t.clone())));
    println!("{}", T::name(&Rc::new(P(t.clone()))));
}
fn i<T: V>(t: P<T>)
where
    P<T>: V,
{
    println!("{}", <T as V>::nth(&t, 0));
    println!("{}", t.go());
    println!("{}", V::go(&t));
}
fn j0() -> Box<impl V + Clone> {
    Box::new(C(8))
}
fn j(t: Box<impl V + Clone>) {
    println!("{}", Some(Ok::<_, i32>(t.clone()).unwrap()).map(|y| y.go()).unwrap());
    let y = {
        let z = [t.clone(), t.clone()].iter().rev().cloned().next().unwrap();
        z
    }
    .clone();
    println!("{}", y.name());
    println!("{}", (*t).clone().go());
    println!("{}", t.nth(1));
}
fn k0() -> impl Deref<Target = impl V + Clone> {
    Box::new("t5")
}
fn k(_: i32) {
    let t = k0();
    println!("{}", t.clone().chars());
    let y = RefCell::new(t.clone()).into_inner();
    println!("{}", y.chars());
    println!("{}", Cell::new(Some(t.clone())).take().unwrap().chars());
    println!("{}", t.chars());
}
fn l0() -> impl Fn() -> P<i32> {
    || P(1)
}
fn l(_: i32) {
    let t = l0();
    println!("{}", Clone::clone(&t().0).add(5));
    println!("{}", t().0.add(5));
}
struct W<T> {
    t: T,
    v: Vec<T>,
}
impl<T: V + Clone> W<T> {
    fn go(&mut self) {
        println!("{}", V::go(&Some(&self.v[0]).cloned().unwrap()));
        println!("{}", (|x: &T| x.clone())(&self.v.iter_mut().next().unwrap()).name());
        println!("{}", (|| self.v[0].clone())().last());
        if let Some(y) = Some({
            let y = {
                let z = P(self.t.clone()).0;
                z
            }
            .clone();
            y
        }) {
            println!("{}", y.nth(3));
        }
        if let Some(y) = Some(self.v[0].clone()) {
            println!("{}", y.go());
        }
    }
}
fn m<T: V + Clone>(t: T) {
    W { v: vec![t.clone(), t.clone()], t }.go();
}
fn main() {
    println!("a");
    a(A(1));
    a(Box::new(A(1)));
    a("x");
    a(1);
    println!("b");
    b(Box::new(A(1)));
    b(true);
    b(&A(1));
    println!("c");
    c(Some(A(1)));
    c(Some(vec![A(1)]));
    c(Some((A(1), 2)));
    c(Some(&A(2)));
    c(Some(0..2));
    println!("d");
    d(Some(A(1)));
    d(Some(vec![A(1)]));
    d(Some("x"));
    d(Some(0..2));
    println!("e");
    e(&Some(A(1)));
    e(&Some("x"));
    e(&Some(C(1)));
    println!("f");
    f(|_| Box::new(A(1)));
    f(|x| x);
    f(|_| "x");
    println!("g");
    g(P(&A(1)));
    g(P(&(0..2)));
    g(P(&true));
    g(P(&"x"));
    println!("h");
    h(1.5);
    h("x");
    h(1);
    h(A(1));
    println!("i");
    i(P(A(1)));
    i(P("x"));
    i(P(Box::new(A(1))));
    println!("j");
    j(j0());
    j(Box::new(A(1)));
    println!("k");
    k(1);
    println!("l");
    l(1);
    println!("m");
    m(A(1));
    m(Box::new(A(1)));
    m(true);
    m("x");
}
