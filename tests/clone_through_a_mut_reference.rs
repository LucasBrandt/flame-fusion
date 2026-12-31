trait R {
    fn clone(&self) -> String {
        "R.clone".into()
    }
    fn to_owned(&self) -> i32 {
        3
    }
}
trait R2 {
    fn clone(&mut self) -> String {
        "R2.clone".into()
    }
}
trait R3 {
    fn clone(self) -> String
    where
        Self: Sized,
    {
        "R3.clone".into()
    }
}
impl R for i32 {}
impl R2 for i32 {}
impl R3 for i32 {}
impl R for String {}
impl R2 for String {}
impl R3 for String {}
impl R for [u8; 2] {}
impl R2 for [u8; 2] {}
impl R3 for [u8; 2] {}
fn a() {
    fn g<T: R + std::fmt::Debug>(mut t: T) {
        let r = &mut t;
        println!("{:?} {:?}", r.clone(), r.to_owned());
        let r = &mut *r;
        println!("{:?}", (&r).clone());
        println!("{:?}", (&mut &mut *r).clone());
        println!("{:?}", (|| r.clone())());
    }
    g(1);
    g("a".to_string());
    g([1, 2]);
}
fn b() {
    fn g<T: R + Clone + std::fmt::Debug>(mut t: T) {
        let r = &mut t;
        println!("{:?} {:?}", R::clone(r), Clone::clone(r));
    }
    g(1);
    g("a".to_string());
    g([1, 2]);
}
fn c() {
    fn g<T: R2 + Clone + std::fmt::Debug>(mut t: T) {
        println!("{:?}", t.clone());
        let r = &mut t;
        println!("{:?}", r.clone());
        println!("{:?}", (&*r).clone());
    }
    g(1);
    g("a".to_string());
    g([1, 2]);
}
fn d() {
    fn g<T: R3 + Copy + std::fmt::Debug>(mut t: T) {
        println!("{:?}", t.clone());
        let r = &mut t;
        println!("{:?}", r.clone());
        println!("{:?}", (&*r).clone());
    }
    g(1);
    g([1, 2]);
    fn h<T: R2 + std::fmt::Debug>(mut t: T) {
        let r = &mut t;
        println!("{:?}", r.clone());
        println!("{:?}", (&*r).clone());
        println!("{:?}", t.clone());
    }
    h(1);
    h("a".to_string());
}
fn main() {
    a();
    b();
    c();
    d();
}
