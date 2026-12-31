// What nobody knows the type of yet can become a trait object: the type is what is said further down, and not the `dyn Tr`.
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
fn a1() {
    let mut y = Default::default();
    let x = ret(y);
    let r: &W<dyn Tr> = &x;
    l!(r.0.hi());
    y = 1u32;
    l!(name(&x));
}

fn a2() {
    let mut y = Default::default();
    let r: &dyn Tr = &y;
    l!(r.hi());
    y = 1u32;
}

fn a3() {
    let mut y = Default::default();
    let r: Box<dyn Tr> = Box::new(y);
    l!(r.hi());
    y = 1u32;
}

fn a4() {
    let mut y = Default::default();
    let b = Box::new(y);
    let r: Box<dyn Tr> = b;
    l!(r.hi());
    y = 1u32;
}

fn a5() {
    let mut y = Default::default();
    let b = Rc::new(y);
    let r: Rc<dyn Tr> = b;
    l!(r.hi());
    y = 1u32;
}

fn a6() {
    let mut y = Default::default();
    let b = Arc::new(RefCell::new(y));
    let r: Arc<RefCell<dyn Tr>> = b;
    l!(r.borrow().hi());
    y = 1u32;
}

fn a7() {
    let mut y = Default::default();
    let b = retb(y);
    let r: Box<W<dyn Tr>> = b;
    l!(r.0.hi());
    y = 1u32;
}

fn a8() {
    let mut y = Default::default();
    let b = &mut ret(y);
    let r: &mut W<dyn Tr> = b;
    l!(r.0.hi());
    y = 1u32;
}

fn a9() {
    let mut y = Vec::new();
    let r: &dyn Debug = &y;
    l!(format!("{:?} {}", r, std::mem::size_of_val(r)));
    y.push(1u8);
}

fn a10() {
    let mut y = Default::default();
    let x = N { a: 1, b: W(y) };
    let r: &N<dyn Tr> = &x;
    l!(r.b.0.hi());
    y = 1u32;
    l!(name(&x));
}

fn a11() {
    let mut y = make();
    let r: &dyn Tr = &y;
    l!(r.hi());
    y = 1u32;
}

fn a12() {
    let mut y = make();
    let r: Pin<Box<dyn Tr>> = Box::pin(y);
    l!(r.hi());
    y = 1u32;
}

fn a13() {
    let mut y = None;
    let r: &dyn Debug = &y;
    l!(std::mem::size_of_val(r));
    y = Some(1u64);
}

fn a14() {
    let mut y = make();
    let r: Option<Box<dyn Tr>> = Some(Box::new(y));
    l!(r.unwrap().hi());
    y = 1u32;
}

fn a15() {
    let mut y = make();
    let r: (u8, Box<dyn Tr>) = (1, Box::new(y));
    l!(r.1.hi());
    y = 1u32;
}

fn a16() {
    let mut y = make();
    let r: [Box<dyn Tr>; 2] = [Box::new(y), Box::new(S)];
    l!(r[0].hi());
    y = 1u32;
}

fn a17() {
    let mut y = make();
    let r: Vec<Box<dyn Tr>> = vec![Box::new(S), Box::new(y)];
    l!(r[1].hi());
    y = 1u32;
}

fn a18() {
    let mut y = make();
    fn f(x: &dyn Tr) {
        l!(x.hi())
    }
    f(&y);
    y = 1u32;
}

fn a19() {
    let mut y = make();
    fn f(x: Box<dyn Tr>) {
        l!(x.hi())
    }
    f(Box::new(y));
    y = 1u32;
}

fn a20() {
    let mut y = make();
    fn f(x: Box<dyn Tr>) {
        l!(x.hi())
    }
    f(bx(y));
    y = 1u32;
}

fn a21() {
    let mut y = make();
    struct H<'a> {
        r: &'a dyn Tr,
    }
    let h = H { r: &y };
    l!(h.r.hi());
    y = 1u32;
}

fn a22() {
    let mut y = make();
    struct H {
        r: Box<dyn Tr>,
    }
    let h = H { r: bx(y) };
    l!(h.r.hi());
    y = 1u32;
}

fn a23() {
    let mut y = make();
    let r: &dyn Tr = match 1 {
        1 => &y,
        _ => &S,
    };
    l!(r.hi());
    y = 1u32;
}

fn a24() {
    let mut y = make();
    let r: &dyn Tr = if true { &y } else { &S };
    l!(r.hi());
    y = 1u32;
}

fn a25() {
    let mut y = make();
    let r = &y as &dyn Tr;
    l!(r.hi());
    y = 1u32;
}

fn a26() {
    let mut y = make();
    let r = Box::new(y) as Box<dyn Tr>;
    l!(r.hi());
    y = 1u32;
}

fn a27() {
    let mut y = make();
    let r: &dyn Tr = { &y };
    l!(r.hi());
    y = 1u32;
}

fn a28() {
    let mut y = make();
    let g = || -> Box<dyn Tr> { Box::new(y) };
    l!(g().hi());
    y = 1u32;
}

fn a29() {
    let mut y = make();
    let g = || -> Box<dyn Tr> {
        return bx(y);
    };
    l!(g().hi());
    y = 1u32;
}

fn a30() {
    let mut y = make();
    let r: &dyn Tr;
    r = &y;
    l!(r.hi());
    y = 1u32;
}

fn a32() {
    let mut y = make();
    let r: &dyn Debug = &(1u8, y);
    l!(std::mem::size_of_val(r));
    y = 1u32;
}

fn a33() {
    let mut y = make();
    let r: Rc<dyn Tr> = Rc::new(y);
    l!(r.hi());
    y = 1u32;
}

fn a34() {
    let mut y = make();
    let r: &RefCell<dyn Tr> = &RefCell::new(y);
    l!(r.borrow().hi());
    y = 1u32;
}

fn a35() {
    let mut y = make();
    let r: &mut dyn Tr = &mut y;
    l!(r.hi());
    y = 1u32;
}

fn a38() {
    let mut y = make();
    let r: &dyn Tr = uid(&y);
    l!(r.hi());
    y = 1u32;
}

fn a40() {
    let r: &dyn Tr = uid(&1u32);
    l!(r.hi());
}

fn a41() {
    let r: Box<dyn Tr> = id(Box::new(1u32));
    l!(r.hi());
}

fn a42() {
    let r: Box<dyn Tr> = bx(1u32);
    l!(r.hi());
}

fn a43() {
    let mut y = make();
    let r: Cell<&dyn Tr> = Cell::new(&y);
    l!(r.get().hi());
    y = 1u32;
}

fn a45() {
    let r: Pin<&u32> = Pin::new(&7);
    let q: Pin<&dyn Tr> = r;
    l!(q.hi());
}

fn a46() {
    let mut y = make();
    let v = &[y, y];
    let r: &[u32] = v;
    l!(r.len());
}

fn a49() {
    let mut y = make();
    let r: Box<[u32]> = Box::new([y, y]);
    l!(r.len());
}

fn a50() {
    let mut y = make();
    let r: *const dyn Tr = &y;
    l!(unsafe { (*r).hi() });
    y = 1u32;
}

fn c1() {
    let y;
    let r: &dyn Tr;
    y = make();
    r = &y;
    l!(r.hi());
    let z: u32 = y;
}

fn c2() {
    let g = |x| {
        let r: &dyn Tr = &x;
        l!(r.hi());
    };
    g(1u32);
}

fn c3() {
    let g = |x| {
        let r: &dyn Tr = x;
        l!(r.hi());
    };
    g(&1u32);
}

fn c4() {
    fn get<T: ?Sized>(_: Option<&T>) -> &'static T {
        l!(type_name::<T>());
        loop {}
    }
    if std::env::args().count() > 5 {
        let x = get(None);
        let r: &dyn Tr = x;
    }
}

fn c5() {
    fn mk<T: ?Sized>() -> Option<Box<T>> {
        l!(type_name::<T>());
        None
    }
    let x = mk();
    if let Some(b) = x {
        let r: Box<dyn Tr> = b;
    }
}

fn c6() {
    fn mk<T: ?Sized>() -> Option<Rc<T>> {
        l!(type_name::<T>());
        None
    }
    let mut x = mk();
    let r: Option<Rc<dyn Tr>> = x.map(|b| b as Rc<dyn Tr>);
}

fn c7() {
    let mut v = Vec::new();
    if false {
        let r: &dyn Tr = &v[0];
    }
    v.push(1u32);
    l!(name(&v));
}

fn c8() {
    let mut v = None;
    if let Some(x) = &v {
        let r: &dyn Tr = x;
    }
    v = Some(1u32);
    l!(name(&v));
}

fn c10() {
    let mut v = Vec::new();
    for x in &v {
        let r: &dyn Tr = x;
    }
    v.push(1u32);
    l!(name(&v));
}

fn c11() {
    let mut v = Vec::new();
    for x in v.iter() {
        let r: &dyn Tr = x;
    }
    v.push(1u32);
    l!(name(&v));
}

fn c12() {
    let mut v = Vec::new();
    v.push(Box::new(make()));
    let r: &dyn Tr = &*v[0];
    l!(r.hi());
    *v[0] = 1u32;
}

fn c13() {
    let c = Cell::new(make());
    let r: &Cell<dyn Tr> = &c;
    c.set(1u32);
    l!(name(&c));
}

fn c14() {
    let b = Box::new(make());
    let r: &dyn Tr = &*b;
    let z: u32 = *b;
    l!(name(&b));
}

fn c15() {
    let b = Box::new(make());
    let r: &dyn Tr = &b;
    let z: u32 = *b;
    l!(name(&b));
    l!(r.hi());
}

fn c17() {
    let w = Rc::downgrade(&Rc::new(make()));
    let r: std::rc::Weak<dyn Tr> = w.clone();
    let z: Option<Rc<u32>> = w.upgrade();
    l!(r.upgrade().is_none());
}

fn c19() {
    let w = std::rc::Weak::new();
    let r: std::rc::Weak<dyn Tr> = w.clone();
    let z: Option<Rc<u32>> = w.upgrade();
    l!(r.upgrade().is_none());
}

fn c20() {
    let x = "7".parse().unwrap();
    let r: &dyn Debug = &x;
    l!(std::mem::size_of_val(r));
    let y: u8 = x;
}

fn c21() {
    let x = (1..4).sum();
    let r: &dyn Debug = &x;
    l!(std::mem::size_of_val(r));
    let y: u8 = x;
}

fn c22() {
    let x = (1..4u8).collect();
    let r: &dyn Debug = &x;
    l!(std::mem::size_of_val(r));
    let y: Vec<u8> = x;
}

fn c23() {
    let x = 3u8.into();
    let r: &dyn Debug = &x;
    l!(std::mem::size_of_val(r));
    let y: u64 = x;
}

fn c24() {
    let x = make();
    let r: &dyn Tr = &x;
    l!(r.hi());
    let y = &x;
    let z: &u32 = y;
}

fn c25() {
    let x = make();
    let r: &(dyn Debug + Send) = &x;
    l!(format!("{:?}", r));
    let y: String = x;
}

fn c26() {
    let mut o = None;
    let g: &mut dyn FnMut() = &mut || {
        o = Some(make());
    };
    g();
    let y: Option<u32> = o;
    l!(y.unwrap());
}

fn c27() {
    let x = make();
    let r: &dyn std::any::Any = &x;
    l!(r.is::<u16>());
    let y: u16 = x;
}

fn c28() {
    let x = make();
    let r: Box<dyn std::any::Any> = Box::new(x);
    l!(r.is::<u16>());
    let y: u16 = x;
}

fn c29() {
    struct G<T>(T);
    impl<T: Default + Debug> G<T> {
        fn go(&self) -> T {
            let x = T::default();
            let r: &dyn Debug = &x;
            l!(format!("{:?}", r));
            x
        }
    }
    l!(G(1u8).go());
}

fn c30() {
    trait One {
        fn n(&self) -> u8;
    }
    impl One for u16 {
        fn n(&self) -> u8 {
            std::mem::size_of_val(self) as u8
        }
    }
    let mut y = make();
    let r: &dyn One = &y;
    l!(r.n());
    y = 7;
}

fn c31() {
    trait One<A> {
        fn n(&self) -> A;
    }
    impl One<u8> for u16 {
        fn n(&self) -> u8 {
            2
        }
    }
    impl One<char> for u16 {
        fn n(&self) -> char {
            'a'
        }
    }
    let mut y = make();
    let r: &dyn One<char> = &y;
    l!(r.n());
    y = 7u16;
}

fn c32() {
    let x = make();
    let r: &dyn Fn() -> u8 = &|| x;
    l!(r());
}

fn c33() {
    let x = make();
    let r: &dyn Tr = if true { &x } else { &1u8 };
    l!(r.hi());
    let y: String = x;
}

fn main() {
    println!("-- a1");
    a1();
    println!("-- a2");
    a2();
    println!("-- a3");
    a3();
    println!("-- a4");
    a4();
    println!("-- a5");
    a5();
    println!("-- a6");
    a6();
    println!("-- a7");
    a7();
    println!("-- a8");
    a8();
    println!("-- a9");
    a9();
    println!("-- a10");
    a10();
    println!("-- a11");
    a11();
    println!("-- a12");
    a12();
    println!("-- a13");
    a13();
    println!("-- a14");
    a14();
    println!("-- a15");
    a15();
    println!("-- a16");
    a16();
    println!("-- a17");
    a17();
    println!("-- a18");
    a18();
    println!("-- a19");
    a19();
    println!("-- a20");
    a20();
    println!("-- a21");
    a21();
    println!("-- a22");
    a22();
    println!("-- a23");
    a23();
    println!("-- a24");
    a24();
    println!("-- a25");
    a25();
    println!("-- a26");
    a26();
    println!("-- a27");
    a27();
    println!("-- a28");
    a28();
    println!("-- a29");
    a29();
    println!("-- a30");
    a30();
    println!("-- a32");
    a32();
    println!("-- a33");
    a33();
    println!("-- a34");
    a34();
    println!("-- a35");
    a35();
    println!("-- a38");
    a38();
    println!("-- a40");
    a40();
    println!("-- a41");
    a41();
    println!("-- a42");
    a42();
    println!("-- a43");
    a43();
    println!("-- a45");
    a45();
    println!("-- a46");
    a46();
    println!("-- a49");
    a49();
    println!("-- a50");
    a50();
    println!("-- c1");
    c1();
    println!("-- c2");
    c2();
    println!("-- c3");
    c3();
    println!("-- c4");
    c4();
    println!("-- c5");
    c5();
    println!("-- c6");
    c6();
    println!("-- c7");
    c7();
    println!("-- c8");
    c8();
    println!("-- c10");
    c10();
    println!("-- c11");
    c11();
    println!("-- c12");
    c12();
    println!("-- c13");
    c13();
    println!("-- c14");
    c14();
    println!("-- c15");
    c15();
    println!("-- c17");
    c17();
    println!("-- c19");
    c19();
    println!("-- c20");
    c20();
    println!("-- c21");
    c21();
    println!("-- c22");
    c22();
    println!("-- c23");
    c23();
    println!("-- c24");
    c24();
    println!("-- c25");
    c25();
    println!("-- c26");
    c26();
    println!("-- c27");
    c27();
    println!("-- c28");
    c28();
    println!("-- c29");
    c29();
    println!("-- c30");
    c30();
    println!("-- c31");
    c31();
    println!("-- c32");
    c32();
    println!("-- c33");
    c33();
}
