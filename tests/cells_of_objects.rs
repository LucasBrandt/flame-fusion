// A Cell, RefCell or UnsafeCell of a reference or a Box can become one of a trait object; and a `&mut` to a number or an enum is one.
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
fn d1() {
    let mut y: u32 = make();
    let r: &mut dyn Tr = &mut y;
    l!(r.hi());
}

fn d2() {
    let r: Cell<&u32> = Cell::new(&7);
    let q: Cell<&dyn Tr> = r;
    l!(q.get().hi());
}

fn d4() {
    let r: Cell<Box<u32>> = Cell::new(Box::new(7));
    let q: Cell<Box<dyn Tr>> = r;
    l!(q.into_inner().hi());
}

fn d5() {
    let r: RefCell<Box<u32>> = RefCell::new(Box::new(7));
    let q: RefCell<Box<dyn Tr>> = r;
    l!(q.borrow().hi());
}

fn d6() {
    let r: RefCell<Rc<u32>> = RefCell::new(Rc::new(7));
    let q: RefCell<Rc<dyn Tr>> = r;
    l!(q.borrow().hi());
}

fn d7() {
    let r: std::cell::UnsafeCell<&u32> = std::cell::UnsafeCell::new(&7);
    let q: std::cell::UnsafeCell<&dyn Tr> = r;
    l!(q.into_inner().hi());
}

fn d8() {
    let r: Pin<Rc<u32>> = Rc::pin(7);
    let q: Pin<Rc<dyn Tr>> = r;
    l!(q.hi());
}

fn d9() {
    let r: Cell<&[u32; 2]> = Cell::new(&[7, 8]);
    let q: Cell<&[u32]> = r;
    l!(q.get().len());
}

fn d10() {
    let r: Cell<&mut u32> = Cell::new(Box::leak(Box::new(7)));
    let q: Cell<&mut dyn Tr> = r;
    l!(q.into_inner().hi());
}

fn d11() {
    let r: Pin<Box<u32>> = Box::pin(7);
    let q: Pin<Box<dyn Tr>> = r;
    l!(q.hi());
}

fn d12() {
    let r: Rc<Cell<u32>> = Rc::new(Cell::new(7));
    let q: Rc<Cell<dyn Tr>> = r;
    l!(unsafe { (*q.as_ptr()).hi() });
}

fn d13() {
    let r: Cell<Option<Box<u32>>> = Cell::new(None);
    let q: Cell<Option<Box<dyn Tr>>> = Cell::new(r.take().map(|x| x as _));
    l!(q.take().is_none());
}

fn d14() {
    let mut y = 5;
    let r: &mut dyn Tr = &mut y;
    l!(r.hi());
    y = 6u32;
}

fn d15() {
    let mut y = None;
    let r: &mut dyn Debug = &mut y;
    l!(std::mem::size_of_val(r));
    y = Some(6u32);
}

fn d17() {
    enum E {
        A(u32),
        B,
    }
    impl Tr for E {
        fn hi(&self) -> String {
            match self {
                E::A(n) => format!("A{n}"),
                E::B => "B".into(),
            }
        }
    }
    let mut e = E::A(3);
    let r: &mut dyn Tr = &mut e;
    l!(r.hi());
    let q: &dyn Tr = &mut e;
    l!(q.hi());
    let b: Box<&mut dyn Tr> = Box::new(&mut e);
    l!(b.hi());
}

fn d18() {
    trait T2 {
        fn a(&self) -> u32;
        fn b(&mut self);
    }
    impl T2 for u32 {
        fn a(&self) -> u32 {
            *self
        }
        fn b(&mut self) {
            *self += 1
        }
    }
    let mut y = 3u32;
    {
        let r: &mut dyn T2 = &mut y;
        r.b();
        l!(r.a());
    }
    l!(y);
}

fn d19() {
    trait T2 {
        fn a(&self) -> u32;
    }
    impl T2 for u32 {
        fn a(&self) -> u32 {
            *self
        }
    }
    let mut y = 3u32;
    {
        let r: &mut dyn T2 = &mut y;
        l!(r.a());
    }
    l!(y);
    let r: &dyn T2 = &mut y;
    l!(r.a());
    let v: Vec<&mut dyn T2> = vec![&mut y];
    l!(v[0].a());
    fn g(x: &mut dyn T2) -> u32 {
        x.a()
    }
    l!(g(&mut y));
    l!(g(&mut 5u32));
}

fn d20() {
    trait T2 {
        fn a(&self) -> u32;
    }
    impl T2 for Option<u32> {
        fn a(&self) -> u32 {
            self.unwrap()
        }
    }
    let mut y = Some(3u32);
    let mut m = [y];
    for x in m.iter_mut() {
        let r: &mut dyn T2 = x;
        l!(r.a());
    }
    if let Some(x) = m.first_mut() {
        let r: &mut dyn T2 = x;
        l!(r.a());
    }
}

fn d21() {
    trait T2 {
        fn a(&self) -> u32;
    }
    impl T2 for u32 {
        fn a(&self) -> u32 {
            *self
        }
    }
    let r = Cell::new(&7u32);
    let q: Cell<&dyn T2> = r;
    l!(q.get().a());
    let r = RefCell::new(Box::new(7u32));
    let q: RefCell<Box<dyn T2>> = r;
    l!(q.borrow().a());
    *q.borrow_mut() = Box::new(9);
    l!(q.borrow().a());
}

fn d22() {
    let r = Cell::new(Box::new(S));
    let q: Cell<Box<dyn Tr>> = r;
    q.set(Box::new(4u8));
    l!("set");
    l!(q.into_inner().hi());
}

fn d23() {
    let r = RefCell::new(&[1u8, 2, 3]);
    let q: RefCell<&[u8]> = r;
    l!(q.borrow().len());
    let r: Cell<fn() -> u8> = Cell::new(|| 3);
    l!(r.get()());
}

fn d24() {
    let r: Rc<Cell<S>> = Rc::new(Cell::new(S));
    let q: Rc<Cell<dyn Tr>> = r;
    l!("x");
}

fn d25() {
    trait T2 {
        fn a(&self) -> u32;
    }
    impl T2 for S {
        fn a(&self) -> u32 {
            8
        }
    }
    let r = std::cell::UnsafeCell::new(S);
    let q: &std::cell::UnsafeCell<dyn T2> = &r;
    l!(unsafe { (*q.get()).a() });
}

fn d26() {
    trait T2 {
        fn a(&self) -> u32;
    }
    impl T2 for u8 {
        fn a(&self) -> u32 {
            8
        }
    }
    let r = std::cell::UnsafeCell::new(3u8);
    let q: &std::cell::UnsafeCell<dyn T2> = &r;
    l!(unsafe { (*q.get()).a() });
}

fn d27() {
    trait T2 {
        fn a(&self) -> u32;
    }
    impl T2 for u8 {
        fn a(&self) -> u32 {
            8
        }
    }
    let r = Rc::new(Cell::new(3u8));
    let q: Rc<Cell<dyn T2>> = r;
    l!(Rc::strong_count(&q));
}

fn a44() {
    let c: Cell<u32> = Cell::new(1);
    let r: Cell<&u32> = Cell::new(&7);
    let q: Cell<&dyn Tr> = r;
    l!(q.get().hi());
}

fn main() {
    println!("-- d1");
    d1();
    println!("-- d2");
    d2();
    println!("-- d4");
    d4();
    println!("-- d5");
    d5();
    println!("-- d6");
    d6();
    println!("-- d7");
    d7();
    println!("-- d8");
    d8();
    println!("-- d9");
    d9();
    println!("-- d10");
    d10();
    println!("-- d11");
    d11();
    println!("-- d12");
    d12();
    println!("-- d13");
    d13();
    println!("-- d14");
    d14();
    println!("-- d15");
    d15();
    println!("-- d17");
    d17();
    println!("-- d18");
    d18();
    println!("-- d19");
    d19();
    println!("-- d20");
    d20();
    println!("-- d21");
    d21();
    println!("-- d22");
    d22();
    println!("-- d23");
    d23();
    println!("-- d24");
    d24();
    println!("-- d25");
    d25();
    println!("-- d26");
    d26();
    println!("-- d27");
    d27();
    println!("-- a44");
    a44();
}
