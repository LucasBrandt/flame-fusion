use std::pin::Pin;
use std::ops::Deref;
trait Own {
    fn as_ref(&mut self) -> &'static str { "ours" }
    fn as_mut(&self) -> &'static str { "ours" }
    fn get_ref(&self) -> &'static str { "ours" }
    fn get_mut(&self) -> &'static str { "ours" }
    fn into_ref(&self) -> &'static str { "ours" }
    fn set(&self, _x: i32) -> &'static str { "ours" }
}
impl Own for i32 {}
impl Own for Option<i32> {}
struct S(i32);
impl Own for S {}
fn kind<T>(_: T) -> String { let n = std::any::type_name::<T>(); n.replace("core::", "").replace("pin::", "").replace("own::", "") }
fn main() {
    let (mut a, mut b) = (1, 2);
    let mut p = Pin::new(&mut a);
    println!("{}", kind(p.as_ref()));
    println!("{}", kind(p.as_mut()));
    p.set(7);
    println!("{}", p);
    p.as_mut().set(8);
    println!("{}", p.as_ref().get_ref());
    println!("{}", (*p).get_ref());
    println!("{}", p.into_ref());
    let q = Pin::new(&b);
    println!("{} {}", q.get_ref(), q.as_ref());
    println!("{}", q.set(3));
    let r = Pin::new(&mut b);
    *r.get_mut() += 1;
    println!("{}", b);
    let mut s = S(3);
    let mut p = Pin::new(&mut s);
    p.set(S(4));
    println!("{}", p.as_ref().get_ref().0);
    println!("{}", p.deref().get_mut());
    let mut bx = Box::pin(5);
    println!("{}", bx.as_ref());
    println!("{}", bx); println!("{}", bx.as_mut());
    blanket::run();
    borrowed();
    its_own::run();
}
mod blanket {
    use super::Pin;
    pub trait All { fn as_mut(&self) -> &'static str { "all" } fn as_ref(self) -> &'static str where Self: Sized { "all" } fn get_ref(self) -> &'static str where Self: Sized { "all" } }
    impl<T> All for T {}
    pub fn run() {
        let mut a = 1;
        let p = Pin::new(&mut a);
        println!("{}", p.as_mut());
        println!("{}", p.as_ref());
        let b = 2;
        println!("{}", Pin::new(&b).get_ref());
    }
}
struct Adds(i32);
impl Adds { fn set(&mut self, n: i32) { self.0 += n; } }
fn put(mut p: Pin<&mut Adds>, n: i32) { p.set(Adds(n)); p.as_mut().set(Adds(n + 1)); p.get_mut().set(1); }
fn borrowed() {
    let mut a = 5;
    let mut p = Pin::new(&mut a);
    { let q = &mut p; q.set(9); println!("{}", q); }
    println!("{}", p); println!("{}", a);
    let mut s = Adds(1);
    put(Pin::new(&mut s), 4);
    println!("{}", s.0);
    let mut c = std::cell::Cell::new(1);
    let mut p = Pin::new(&mut c);
    p.set(std::cell::Cell::new(2));
    p.as_ref().get_ref().set(3);
    { let q = &mut p; q.set(std::cell::Cell::new(4)); println!("{:?} {} {}", q, q.get(), q.as_ref().get()); }
    println!("{:?}", c);
}
mod its_own {
    use super::Pin;
    trait Own {
        fn as_mut(&self) -> &'static str { "ours" }
        fn as_ref(self) -> &'static str where Self: Sized { "ours" }
        fn clone(self) -> &'static str where Self: Sized { "ours" }
        fn take(&self) -> &'static str { "ours" }
    }
    impl Own for Pin<Box<i32>> {}
    impl Own for Pin<&mut i32> {}
    impl Own for Pin<&mut Option<u8>> {}
    impl Own for Option<Pin<Box<i32>>> {}
    pub fn run() {
        let p = Box::pin(1);
        println!("{}", p.as_mut());
        println!("{}", p.clone());
        let mut n = 1;
        println!("{}", Pin::new(&mut n).as_mut());
        println!("{}", Pin::new(&mut n).as_ref());
        println!("{}", Pin::new(&mut Some(1u8)).as_mut());
        let p = Some(Box::pin(1));
        println!("{} {}", p.as_mut(), p.take());
    }
}
