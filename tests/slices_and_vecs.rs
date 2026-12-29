// A trait for [X], for Vec<X> and for [X; N], and for str, String and &X: which one is it?
mod u1 {
use std::fmt::{self, Debug, Display}; use std::rc::Rc; use std::cell::{Cell, RefCell}; use std::borrow::Cow; use std::collections::*;
// coercions
trait T { fn n(&self) -> String; } #[derive(Debug, Clone)] struct A(i32); #[derive(Debug, Clone)] struct B(String); impl T for A { fn n(&self) -> String { format!("A{}", self.0) } } impl T for B { fn n(&self) -> String { format!("B{}", self.0) } } impl T for Box<dyn T> { fn n(&self) -> String { format!("box({})", (**self).n()) } } impl<X: T + ?Sized> T for &X { fn n(&self) -> String { format!("ref({})", (**self).n()) } } impl<X: T> T for [X] { fn n(&self) -> String { self.iter().map(|x| x.n()).collect::<Vec<_>>().join(",") } } impl<X: T> T for Vec<X> { fn n(&self) -> String { format!("vec[{}]", self[..].n()) } } impl T for fn(i32) -> i32 { fn n(&self) -> String { format!("fn{}", self(1)) } } impl T for () { fn n(&self) -> String { "unit".into() } } impl<X: T, const N: usize> T for [X; N] { fn n(&self) -> String { format!("arr{}[{}]", N, self[..].n()) } } impl<X: T, Y: T> T for (X, Y) { fn n(&self) -> String { format!("({};{})", self.0.n(), self.1.n()) } } impl T for str { fn n(&self) -> String { format!("str:{}", self) } } impl T for String { fn n(&self) -> String { format!("String:{}", self) } } impl<X: T> T for Option<X> { fn n(&self) -> String { match self { Some(x) => format!("Some({})", x.n()), None => "None".into() } } } impl<X: T + ?Sized> T for Rc<X> { fn n(&self) -> String { format!("rc({})", (**self).n()) } }
fn g<X: T + ?Sized>(x: &X) -> String { x.n() } fn v<X: T>(x: X) -> String { x.n() } fn d(x: &dyn T) -> String { x.n() } fn i(x: impl T) -> String { x.n() } fn inc(x: i32) -> i32 { x + 1 }
pub fn main() {
    let a = A(1); let b: Box<dyn T> = Box::new(B("x".into())); println!("{} {} {} {}", g(&a), v(&a), d(&a), i(&&a)); println!("{} {} {} {}", g(&b), g(&*b), d(&b), d(b.as_ref())); println!("{} {}", v(b), v(vec![A(1), A(2)]));
    let vs: Vec<Box<dyn T>> = vec![Box::new(a.clone()), Box::new(())]; println!("{} {} {}", vs.n(), vs[0].n(), g(&vs[..])); let r: Rc<dyn T> = Rc::new(a.clone()); println!("{} {} {}", r.n(), v(r.clone()), g(&*r)); let f: fn(i32) -> i32 = inc; println!("{}", v(f)); println!("{} {} {}", [a.clone(), A(3)].n(), v([A(4)]), g(&[A(4)][..]));
    println!("{} {} {} {} {}", v("s"), g("s"), v(String::from("t")), g(&String::from("t")), v(&String::from("u"))); println!("{} {} {}", v((A(1), "z")), v(Some(A(2))), v(None::<A>)); let s: &str = &String::from("deref"); println!("{}", g(s)); let bs: &[Box<dyn T>] = &[Box::new(1.0f32 as i32).into_a()]; println!("{}", g(bs)); let refs = [&a as &dyn T, &()]; println!("{}", refs.n()); for x in refs { print!("{} ", x.n()); } println!();
}
trait IntoA { fn into_a(self) -> Box<dyn T>; } impl IntoA for Box<i32> { fn into_a(self) -> Box<dyn T> { Box::new(A(*self)) } }
}

mod v1 {
trait T { fn n(&self) -> String; } #[derive(Clone)] struct A(i32); impl T for A { fn n(&self) -> String { format!("A{}", self.0) } }
impl<X: T> T for [X] { fn n(&self) -> String { format!("slice{}", self.len()) } } impl<X: T> T for Vec<X> { fn n(&self) -> String { format!("vec[{}]", self[..].n()) } } impl<X: T, const N: usize> T for [X; N] { fn n(&self) -> String { format!("arr{}[{}]", N, self[..].n()) } }
fn g<X: T + ?Sized>(x: &X) -> String { x.n() } fn v<X: T>(x: X) -> String { x.n() } fn d(x: &dyn T) -> String { x.n() } fn h<X: T + ?Sized>(x: &X) -> String { T::n(x) }
pub fn main() {
    let a = vec![A(1), A(2)]; let r = [A(3)];
    println!("{} {} {}", a.n(), r.n(), a[..].n());
    println!("{} {} {}", g(&a), g(&r), g(&a[..])); println!("{} {}", v(a.clone()), v(r.clone())); println!("{} {}", d(&a), d(&r)); println!("{} {} {}", h(&a), h(&r), h(&r[..])); println!("{} {} {}", T::n(&a), <[A] as T>::n(&a), <Vec<A> as T>::n(&a));
    let vv = vec![a.clone()]; println!("{} {}", vv.n(), vv[0].n()); let b: Box<dyn T> = Box::new(a); println!("{}", b.n()); let s: Box<[A]> = Box::new([A(1)]); println!("{}", s.n());
}
}

mod v2 {
trait K { const N: &'static str; type O: std::fmt::Debug + Default; fn o(&self) -> Self::O { Default::default() } } impl K for [i32] { const N: &'static str = "slice"; type O = i32; } impl K for Vec<i32> { const N: &'static str = "vec"; type O = String; } impl K for [i32; 2] { const N: &'static str = "arr"; type O = char; }
fn k<X: K + ?Sized>(x: &X) -> String { format!("{} {:?}", X::N, x.o()) }
pub fn main() { let v = vec![1, 2]; println!("{} {} {} {:?} {:?} {:?}", k(&v), k(&v[..]), k(&[1, 2]), v.o(), v[..].o(), [3, 4].o()); println!("{} {} {}", <Vec<i32> as K>::N, <[i32]>::N, <[i32; 2]>::N); }
}

mod v3 {
trait T { fn n(&self) -> String; } impl T for str { fn n(&self) -> String { format!("str:{}", self) } } impl T for String { fn n(&self) -> String { format!("String:{}", self) } }
impl<X: T + ?Sized> T for &X { fn n(&self) -> String { format!("ref({})", (**self).n()) } }
fn g<X: T + ?Sized>(x: &X) -> String { x.n() } fn v<X: T>(x: X) -> String { x.n() }
pub fn main() { println!("{}", g("s")); println!("{}", v(String::from("t"))); println!("{}", v(&String::from("u"))); println!("{}", v("s")); }
}

mod v4 {
trait T { fn n(&self) -> String; } struct A(i32); impl T for A { fn n(&self) -> String { "A".into() } } impl T for i32 { fn n(&self) -> String { "i32".into() } }
impl<X: T + ?Sized> T for &X { fn n(&self) -> String { format!("ref({})", (**self).n()) } } impl<X: T + ?Sized> T for &mut X { fn n(&self) -> String { format!("mut({})", (**self).n()) } }
impl<X: T, Y: T> T for (X, Y) { fn n(&self) -> String { format!("({};{})", self.0.n(), self.1.n()) } }
fn g<X: T + ?Sized>(x: &X) -> String { x.n() } fn v<X: T>(x: X) -> String { x.n() }
pub fn main() { let mut a = A(1); println!("{}", v(&a)); println!("{}", v(&&a)); println!("{} {}", v((&a, 1)), v(&(A(1), &2))); println!("{}", g(&&a)); println!("{}", v(&mut a)); println!("{} {}", (&a).n(), (&&a).n()); println!("{}", (&1).n()); let r = &a; println!("{} {}", r.n(), T::n(r)); println!("{}", T::n(&r)); }
}

fn main() {
    u1::main();
    v1::main();
    v2::main();
    v3::main();
    v4::main();
}
