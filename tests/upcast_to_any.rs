use std::any::Any;
trait Key: Any { fn name(&self) -> String { "key".into() } }
impl<T: Any> Key for T {}
trait Bare: Any {}
impl<T: Any> Bare for T {}
trait Sub: Bare {}
impl Sub for u32 {}
impl Sub for String {}
fn ask(x: &dyn Bare) { println!("{:?}", (x as &dyn Any).downcast_ref::<u32>()); }
fn ask2(x: &dyn Sub) { let a: &dyn Any = x; println!("{:?} {:?}", a.downcast_ref::<u32>(), a.downcast_ref::<String>()); println!("{}", a.is::<String>()); }
fn ask3(x: Box<dyn Key>) { println!("{}", x.name()); let a: Box<dyn Any> = x; println!("{:?}", a.downcast::<i32>().map(|x| *x).ok()); }
fn change(x: &mut dyn Bare) { let a: &mut dyn Any = x; if let Some(n) = a.downcast_mut::<u32>() { *n += 1 } }
fn main() {
    ask(&5u32); ask(&"x");
    ask2(&6u32); ask2(&String::from("s"));
    ask3(Box::new(7)); ask3(Box::new('c'));
    more::go(); let mut n = 8u32; change(&mut n); println!("{n}");
}
mod more {
    use std::any::Any; use std::error::Error; use std::fmt; use std::rc::Rc;
    #[derive(Debug)] struct Oops(u8);
    impl fmt::Display for Oops { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "oops {}", self.0) } }
    impl Error for Oops {}
    trait Mine: Error { fn code(&self) -> i32; }
    impl Mine for Oops { fn code(&self) -> i32 { 3 } }
    trait Shape: Any + fmt::Debug { fn area(&self) -> i32 { 1 } }
    impl Shape for u8 {}
    #[derive(Debug, PartialEq)] enum E { A, B(u8) }
    impl Shape for E {}
    impl Shape for Vec<u8> {}
    pub fn go() {
        let m: Box<dyn Mine> = Box::new(Oops(1));
        println!("{} {:?} {}", m, m, m.code());
        let e: &dyn Error = &*m;
        println!("{} {:?} {:?}", e, e, e.downcast_ref::<Oops>().map(|o| o.0));
        let e: Box<dyn Error> = m;
        println!("{} {}", e, e.is::<Oops>());
        let all: Vec<Rc<dyn Shape>> = vec![Rc::new(1u8), Rc::new(E::B(2)), Rc::new(vec![1u8]), Rc::new(E::A)];
        for s in &all {
            println!("{:?} {}", s, s.area());
            let a: &dyn Any = &**s;
            println!("{:?} {:?} {:?}", a, a.downcast_ref::<E>(), a.downcast_ref::<Vec<u8>>());
            let a: Rc<dyn Any> = s.clone();
            println!("{} {}", Rc::strong_count(s), a.downcast::<u8>().is_ok());
        }
        let mut v: Box<dyn Shape> = Box::new(E::A);
        { let a: &mut dyn Any = &mut *v; *a.downcast_mut::<E>().unwrap() = E::B(9); }
        println!("{:?}", v);
        let a = v as Box<dyn Any>;
        println!("{:?}", a.downcast::<E>().unwrap());
    }
}
