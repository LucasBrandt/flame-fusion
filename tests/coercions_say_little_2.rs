// The same through calls, fields, collections and `?`.
#![allow(warnings)]
use std::any::type_name;
use std::cell::*;
use std::fmt::Debug;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
trait Tr {
    fn hi(&self) -> String {
        format!("{} {}", type_name::<Self>(), std::mem::size_of_val(self))
    }
}
impl Tr for u8 {}
impl Tr for u32 {}
impl Tr for String {}
impl<T: Tr> Tr for Box<T> {}
struct W<T: ?Sized>(T);
struct N<T: ?Sized> {
    a: u8,
    b: W<T>,
}
fn ret<T>(x: T) -> W<T> {
    W(x)
}
fn retb<T>(x: T) -> Box<W<T>> {
    Box::new(W(x))
}
fn name<T: ?Sized>(_: &T) -> String {
    type_name::<T>().to_string()
}
fn id<T>(x: T) -> T {
    x
}
fn rid<T>(x: &T) -> &T {
    println!("{}", type_name::<T>());
    x
}
fn uid<T: ?Sized>(x: &T) -> &T {
    println!("{}", type_name::<T>());
    x
}
fn make<T: Default>() -> T {
    println!("make {}", type_name::<T>());
    T::default()
}
fn bx<T>(x: T) -> Box<T> {
    println!("bx {}", type_name::<T>());
    Box::new(x)
}
struct S;
impl Tr for S {}
impl Drop for S {
    fn drop(&mut self) {
        println!("drop S")
    }
}
macro_rules! l {
    ($e:expr) => {
        println!("{}", $e)
    };
}
trait Who {
    fn who() -> String
    where
        Self: Sized;
    fn me(&self) -> String;
}
impl Who for u8 {
    fn who() -> String {
        "u8".into()
    }
    fn me(&self) -> String {
        "a u8".into()
    }
}
impl Who for String {
    fn who() -> String {
        "String".into()
    }
    fn me(&self) -> String {
        "a String".into()
    }
}
impl<T: Who + ?Sized> Who for Box<T> {
    fn who() -> String {
        "Box".into()
    }
    fn me(&self) -> String {
        format!("Box of {}", (**self).me())
    }
}
fn wbx<T: Who>(x: T) -> Box<T> {
    l!(T::who());
    Box::new(x)
}
fn opt<T>(x: T) -> Option<T> {
    l!(type_name::<T>());
    Some(x)
}
fn two<T>(a: T, b: T) -> T {
    l!(type_name::<T>());
    a
}
fn mk<T: Default>() -> T {
    l!(type_name::<T>());
    T::default()
}
struct D<T: ?Sized>(u8, T);
impl<T: ?Sized> Drop for D<T> {
    fn drop(&mut self) {
        l!(format!("drop D {} {}", self.0, type_name::<T>()));
    }
}
fn g2() {
    fn g<T: ?Sized + Who>(x: &T) {
        l!(type_name::<T>());
    }
    let b: Box<dyn Who> = Box::new(1u8);
    g(&*b);
    g(&b);
    g(b.as_ref());
    let r: &dyn Who = &1u8;
    g(r);
    g(&r_id(r));
    fn r_id(x: &dyn Who) -> String {
        x.me()
    }
}

fn g3() {
    fn g<T: ?Sized>(a: &T, b: &T) {
        l!(type_name::<T>());
    }
    let r: &dyn Who = &1u8;
    g(r, &2u8);
    g(r, r);
}

fn g4() {
    fn g<T: ?Sized>(a: Box<T>) -> Box<T> {
        l!(type_name::<T>());
        a
    }
    let r: Box<dyn Who> = g(Box::new(1u8));
    l!(r.me());
    let q: Box<[u8]> = g(Box::new([1u8, 2]));
    l!(q.len());
}

fn g8() {
    struct P<'a, T: ?Sized>(&'a T);
    impl<'a, T: ?Sized> P<'a, T> {
        fn n(&self) {
            l!(type_name::<T>());
        }
    }
    let p: P<dyn Who> = P(&1u8);
    p.n();
    let p = P(&1u8);
    p.n();
    let p: P<[u8]> = P(&[1u8, 2]);
    p.n();
    let p = P::<dyn Who>(&1u8);
    p.n();
}

fn g9() {
    struct P<T: ?Sized>(Box<T>);
    impl<T: ?Sized> P<T> {
        fn new(b: Box<T>) -> Self {
            P(b)
        }
        fn n(&self) {
            l!(type_name::<T>());
        }
    }
    let p: P<dyn Who> = P::new(Box::new(1u8));
    p.n();
    let p = P::new(Box::new(1u8));
    p.n();
    let p = P::<dyn Who>::new(Box::new(2u8));
    p.n();
}

fn g10() {
    let v: Vec<Rc<RefCell<dyn Who>>> = vec![Rc::new(RefCell::new(1u8)), Rc::new(RefCell::new(String::new()))];
    l!(v[1].borrow().me());
    l!(v[0].borrow().me());
}

fn g11() {
    let v = [1u8, 2].iter().map(|x| Box::new(*x) as Box<dyn Who>).collect::<Vec<_>>();
    l!(v[1].me());
    let w: Vec<Box<dyn Who>> = (0..2u8)
        .map(|x| -> Box<dyn Who> {
            if x > 0 {
                Box::new(x)
            } else {
                Box::new(String::new())
            }
        })
        .collect();
    l!(w[0].me());
}

fn g12() {
    let o: Option<Box<dyn Who>> = Some(1u8).map(|x| Box::new(x) as Box<dyn Who>);
    l!(o.as_ref().unwrap().me());
    let p = o.unwrap_or_else(|| Box::new(String::new()));
    l!(p.me());
    let q: Option<Box<dyn Who>> = None;
    l!(q.unwrap_or(Box::new(String::new())).me());
}

fn g13() {
    let mut y = mk();
    let q: Option<Box<dyn Who>> = None;
    l!(q.unwrap_or(Box::new(y)).me());
    y = 5u8;
}

fn g14() {
    let mut y = mk();
    let q: Option<&dyn Who> = None;
    l!(q.unwrap_or(&y).me());
    y = 5u8;
}

fn g15() {
    let mut y = mk();
    let q: Option<&dyn Who> = Some(&y);
    l!(q.unwrap().me());
    y = 5u8;
}

fn g16() {
    let mut y = mk();
    let mut q: Vec<&dyn Who> = Vec::new();
    q.push(&y);
    q.extend([&y as &dyn Who]);
    l!(q[1].me());
    y = 5u8;
}

fn g17() {
    let mut y = mk();
    let mut q = std::collections::BTreeMap::<u8, Rc<dyn Who>>::new();
    q.insert(1, Rc::new(y));
    q.entry(3).or_insert_with(|| Rc::new(mk::<String>()));
    l!(q[&1].me());
    l!(q[&3].me());
    y = 5u8;
}

fn g21() {
    let mut y = mk();
    struct A<'a> {
        a: Option<&'a dyn Who>,
        b: [Box<dyn Who>; 1],
    }
    let a = A {
        a: Some(&y),
        b: [Box::new(y)],
    };
    l!(a.a.unwrap().me());
    l!(a.b[0].me());
    y = 7u8;
}

fn g22() {
    let mut y = mk();
    fn f(v: &[&dyn Who]) {
        for x in v {
            l!(x.me());
        }
    }
    f(&[&y, &String::new()]);
    y = 7u8;
}

fn g23() {
    let mut y = mk();
    enum E<'a> {
        R(&'a dyn Who),
        B { b: Box<dyn Who> },
    }
    let e = [E::R(&y), E::B { b: Box::new(y) }];
    for e in &e {
        match e {
            E::R(x) => l!(x.me()),
            E::B { b } => l!(b.me()),
        }
    }
    y = 7u8;
}

fn g24() {
    trait Mk {
        fn mk(&self) -> Box<dyn Who>;
    }
    struct Z;
    impl Mk for Z {
        fn mk(&self) -> Box<dyn Who> {
            let mut y = mk();
            let b = Box::new(y);
            y = 9u8;
            b
        }
    }
    l!(Z.mk().me());
}

fn g25() {
    fn f() -> Result<Box<dyn Who>, Box<dyn std::error::Error>> {
        let mut y = mk();
        let n: u8 = "300".parse()?;
        y = n;
        Ok(Box::new(y))
    }
    l!(f().is_err());
    fn g() -> Result<Box<dyn Who>, String> {
        let x = "3".parse().unwrap();
        let b: Box<u8> = Box::new(x);
        Ok(b)
    }
    l!(g().unwrap().me());
}

fn g27() {
    let x = "7".parse().unwrap();
    let w: &dyn Who = &x;
    l!(w.me());
    let y: u8 = x;
}

fn g28() {
    let x = Default::default();
    let v: Vec<Box<dyn Who>> = vec![Box::new(x)];
    l!(v[0].me());
    let y: String = x_id(String::new());
    fn x_id(x: String) -> String {
        x
    }
    let z = [0u8, x];
}

fn g29() {
    let r: &dyn Who = &mk::<u8>() as &dyn Who;
    l!(r.me());
    let s = &mk::<String>() as &dyn Who as *const dyn Who;
}

fn main() {
    println!("-- g2");
    g2();
    println!("-- g3");
    g3();
    println!("-- g4");
    g4();
    println!("-- g8");
    g8();
    println!("-- g9");
    g9();
    println!("-- g10");
    g10();
    println!("-- g11");
    g11();
    println!("-- g12");
    g12();
    println!("-- g13");
    g13();
    println!("-- g14");
    g14();
    println!("-- g15");
    g15();
    println!("-- g16");
    g16();
    println!("-- g17");
    g17();
    println!("-- g21");
    g21();
    println!("-- g22");
    g22();
    println!("-- g23");
    g23();
    println!("-- g24");
    g24();
    println!("-- g25");
    g25();
    println!("-- g27");
    g27();
    println!("-- g28");
    g28();
    println!("-- g29");
    g29();
}
