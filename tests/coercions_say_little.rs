// Which type is meant, and whose impl, where something becomes a trait object on its way.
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
fn f1() {
    let r: Box<W<dyn Tr>> = Box::new(W(mk::<u32>()));
    l!(r.0.hi());
}

fn f2() {
    let r: Rc<W<dyn Tr>> = Rc::new(W(1u32));
    l!(r.0.hi());
}

fn f3() {
    let r: Box<D<dyn Tr>> = Box::new(D(1, 1u32));
    drop(r);
}

fn f4() {
    let r: &D<dyn Tr> = &D(1, 1u32);
    l!(r.1.hi());
}

fn f5() {
    let r: Box<dyn Who> = wbx(Box::new(1u8));
    l!(r.me());
}

fn f6() {
    let r: Box<dyn Who> = wbx(1u8);
    l!(r.me());
}

fn f7() {
    let r: Option<Box<dyn Who>> = opt(Box::new(1u8));
    l!(r.unwrap().me());
}

fn f8() {
    let r: Box<dyn Who> = two(Box::new(1u8), Box::new(String::new()));
    l!(r.me());
}

fn f9() {
    let r: Box<dyn Who> = id(Box::new(1u8));
    l!(name(&r));
}

fn f10() {
    let r: Vec<Box<dyn Who>> = vec![Box::new(1u8), Box::new(Box::new(String::new()))];
    for x in &r {
        l!(x.me());
    }
}

fn f11() {
    let r: Box<dyn Debug> = Box::new(mk::<Vec<u8>>());
    l!(format!("{:?}", r));
}

fn f12() {
    let mut y = mk();
    let r: Box<W<dyn Tr>> = Box::new(W(y));
    l!(r.0.hi());
    y = 3u32;
}

fn f13() {
    let mut y = mk();
    let r: Box<N<dyn Tr>> = Box::new(N { a: 1, b: W(y) });
    l!(r.b.0.hi());
    y = 3u32;
}

fn f14() {
    let mut y = mk();
    let r: &N<dyn Tr> = &N { a: 1, b: W(y) };
    l!(r.b.0.hi());
    y = 3u32;
}

fn f15() {
    let r: Box<dyn Who> = if true { Box::new(1u8) } else { Box::new(String::new()) };
    l!(r.me());
}

fn f16() {
    let r: Box<dyn Who> = Box::<_>::new(1u8);
    l!(r.me());
}

fn f18() {
    let r: Box<[u8]> = Default::default();
    l!(r.len());
    let s: Box<str> = Default::default();
    l!(s.len());
}

fn f20() {
    let r: Result<Box<dyn Who>, u8> = Ok(1u8).map(|x: u8| -> Box<dyn Who> { Box::new(x) });
    l!(r.unwrap().me());
}

fn f21() {
    let f = |x: u8| -> Box<dyn Who> {
        if x > 1 {
            return Box::new(x);
        }
        Box::new(String::new())
    };
    l!(f(2).me());
    l!(f(0).me());
}

fn f22() {
    let mut v: Vec<Box<dyn Who>> = Vec::new();
    v.push(Box::new(mk::<u8>()));
    v.push(wbx(String::new()));
    v.insert(0, Box::new(Box::new(4u8)));
    for x in &v {
        l!(x.me());
    }
}

fn f23() {
    let r: Rc<RefCell<dyn Who>> = Rc::new(RefCell::new(1u8));
    l!(r.borrow().me());
}

fn f24() {
    let r: Rc<dyn Who> = Rc::from(Box::new(1u8) as Box<dyn Who>);
    l!(r.me());
}

fn f25() {
    let r: Rc<dyn Who> = Rc::new(Box::new(1u8));
    l!(r.me());
}

fn f26() {
    let r: &dyn Who = &Box::new(1u8);
    l!(r.me());
}

fn f27() {
    let b: Box<dyn Who> = Box::new(1u8);
    let r: &dyn Who = &b;
    l!(r.me());
    let q: &dyn Who = &*b;
    l!(q.me());
}

fn f28() {
    let b: Box<dyn Who> = Box::new(1u8);
    let r: Box<dyn Who> = Box::new(b);
    l!(r.me());
}

fn f29() {
    let r = [Box::new(1u8) as Box<dyn Who>, Box::new(String::new())];
    l!(r[1].me());
}

fn f30() {
    let r = match 3 {
        1 => Box::new(1u8) as Box<dyn Who>,
        _ => Box::new(String::new()),
    };
    l!(r.me());
}

fn f31() {
    let r: (Box<dyn Who>, &dyn Who) = (wbx(1u8), &String::new());
    l!(r.0.me());
    l!(r.1.me());
}

fn f32() {
    let (a, b): (Box<dyn Who>, Box<dyn Who>) = (wbx(1u8), wbx(Box::new(1u8)));
    l!(b.me());
}

fn f33() {
    let x: Box<dyn Who> = {
        let t = wbx(1u8);
        t
    };
    l!(x.me());
}

fn f34() {
    let x: Box<dyn Who>;
    x = wbx(1u8);
    l!(x.me());
}

fn f35() {
    let mut m = std::collections::HashMap::<u8, Box<dyn Who>>::new();
    m.insert(1, Box::new(1u8));
    m.entry(2).or_insert(Box::new(String::new()));
    m.entry(3).or_insert_with(|| Box::new(Box::new(2u8)));
    for k in 1..4 {
        l!(m[&k].me());
    }
}

fn f36() {
    let x = loop {
        break Box::new(1u8) as Box<dyn Who>;
    };
    l!(x.me());
    let y: Box<dyn Who> = loop {
        if true {
            break Box::new(1u8);
        }
        break Box::new(String::new());
    };
    l!(y.me());
}

fn f37() {
    let x: Box<dyn Who> = 'a: {
        if true {
            break 'a Box::new(1u8);
        }
        Box::new(String::new())
    };
    l!(x.me());
}

fn f38() {
    let mut y = mk();
    let x: Box<dyn Who> = 'a: {
        if true {
            break 'a Box::new(y);
        }
        Box::new(String::new())
    };
    l!(x.me());
    y = 1u8;
}

fn f39() {
    let mut y = mk();
    let x: Box<dyn Who> = loop {
        break Box::new(y);
    };
    l!(x.me());
    y = 1u8;
}

fn f40() {
    let o: Option<&dyn Who> = Some(&1u8);
    l!(o.map_or("".to_string(), |x| x.me()));
    let p: Option<Rc<dyn Who>> = Some(Rc::new(String::new()));
    l!(p.unwrap().me());
}

fn f41() {
    let mut y = None;
    let o: &dyn Debug = &y;
    l!(std::mem::size_of_val(o));
    y = Some([1u16; 3]);
}

fn f42() {
    let mut y = mk();
    let f: &dyn Fn() -> u32 = &|| y;
    l!(f());
}

fn f43() {
    let mut it = None;
    {
        let r: &mut dyn FnMut(Option<std::vec::IntoIter<u8>>) = &mut |x| it = x;
        r(Some(vec![1].into_iter()));
    }
    let mut it = it.unwrap();
    let d: &mut dyn Iterator<Item = u8> = &mut it;
    l!(d.next().unwrap());
}

fn f46() {
    let mut y = mk();
    let d: &dyn Iterator<Item = u8> = &y;
    l!(format!("{:?}", d.size_hint()));
    let z: std::ops::Range<u8> = y;
}

fn f48() {
    let mut y = mk();
    let d: &mut dyn std::fmt::Write = &mut y;
    d.write_str("abc").unwrap();
    l!(y);
    let z: String = y;
}

fn f49() {
    let mut y = mk();
    let d: &mut dyn std::io::Write = &mut y;
    d.write_all(b"abc").unwrap();
    l!(name(&y));
    let z: Vec<u8> = y;
}

fn f50() {
    let mut y = mk();
    let d: &dyn std::fmt::Display = &y;
    l!(d);
    let z: String = y;
}

fn f51() {
    let mut y = mk();
    let d: &(dyn std::error::Error + Send) = &y;
    l!(d);
    let z: std::fmt::Error = y;
}

fn f52() {
    let mut y = mk();
    let d: &(dyn Send + Sync) = &y;
    l!(std::mem::size_of_val(d));
    let z: u16 = y;
}

fn f53() {
    let mut y = mk();
    let d: Rc<dyn std::any::Any> = Rc::new(y);
    l!(d.downcast::<u16>().is_ok());
    let z: u16 = y;
}

fn f54() {
    let r: Rc<dyn Who> = (Box::new(1u8) as Box<dyn Who>).into();
    l!(r.me());
    let q: Arc<dyn Who> = Arc::from(wbx(1u8) as Box<dyn Who>);
    l!(q.me());
}

fn f55() {
    let r: Rc<Box<dyn Who>> = Rc::from(Box::new(1u8) as Box<dyn Who>);
    l!(r.me());
    l!(name(&r));
    let r: Rc<u8> = Rc::from(Box::new(1u8));
    l!(r.me());
}

fn f56() {
    let r: Rc<[u8]> = Rc::from(Box::new([1u8, 2]) as Box<[u8]>);
    l!(r.len());
    let s: Rc<str> = Rc::from(String::from("abc").into_boxed_str());
    l!(s);
}

fn f58() {
    let x = loop {
        if false {
            break None;
        }
        break Some(Box::new(1u8) as Box<dyn Who>);
    };
    l!(x.unwrap().me());
    let y: u64 = loop {
        break 5;
    };
    l!(std::mem::size_of_val(&y));
    let z: &[u8] = loop {
        break &[1, 2];
    };
    l!(z.len());
}

fn f59() {
    let x: &dyn Who = 'a: {
        if std::env::args().count() > 4 {
            break 'a &7u8;
        }
        let y: &String = &String::from("x");
        let z: &'static String = Box::leak(Box::new(String::new()));
        z
    };
    l!(x.me());
    let q: Option<u16> = 'b: {
        for i in 0..4 {
            if i == 2 {
                break 'b Some(i);
            }
        }
        None
    };
    l!(q.unwrap());
}

fn f60() {
    let x: Box<dyn Fn(u8) -> u8> = loop {
        if false {
            break Box::new(|x| x);
        }
        break Box::new(|x| x + 1);
    };
    l!(x(1));
    let s: String = loop {
        break "a".into();
    };
    l!(s);
}

fn main() {
    println!("-- f1");
    f1();
    println!("-- f2");
    f2();
    println!("-- f3");
    f3();
    println!("-- f4");
    f4();
    println!("-- f5");
    f5();
    println!("-- f6");
    f6();
    println!("-- f7");
    f7();
    println!("-- f8");
    f8();
    println!("-- f9");
    f9();
    println!("-- f10");
    f10();
    println!("-- f11");
    f11();
    println!("-- f12");
    f12();
    println!("-- f13");
    f13();
    println!("-- f14");
    f14();
    println!("-- f15");
    f15();
    println!("-- f16");
    f16();
    println!("-- f18");
    f18();
    println!("-- f20");
    f20();
    println!("-- f21");
    f21();
    println!("-- f22");
    f22();
    println!("-- f23");
    f23();
    println!("-- f24");
    f24();
    println!("-- f25");
    f25();
    println!("-- f26");
    f26();
    println!("-- f27");
    f27();
    println!("-- f28");
    f28();
    println!("-- f29");
    f29();
    println!("-- f30");
    f30();
    println!("-- f31");
    f31();
    println!("-- f32");
    f32();
    println!("-- f33");
    f33();
    println!("-- f34");
    f34();
    println!("-- f35");
    f35();
    println!("-- f36");
    f36();
    println!("-- f37");
    f37();
    println!("-- f38");
    f38();
    println!("-- f39");
    f39();
    println!("-- f40");
    f40();
    println!("-- f41");
    f41();
    println!("-- f42");
    f42();
    println!("-- f43");
    f43();
    println!("-- f46");
    f46();
    println!("-- f48");
    f48();
    println!("-- f49");
    f49();
    println!("-- f50");
    f50();
    println!("-- f51");
    f51();
    println!("-- f52");
    f52();
    println!("-- f53");
    f53();
    println!("-- f54");
    f54();
    println!("-- f55");
    f55();
    println!("-- f56");
    f56();
    println!("-- f58");
    f58();
    println!("-- f59");
    f59();
    println!("-- f60");
    f60();
}
