use std::ops::Deref;
trait V {
    fn chars(&self) -> &'static str {
        "V"
    }
    fn len(&self) -> &'static str {
        "V.len"
    }
}
impl V for &'static str {}
impl V for Vec<i32> {}
impl V for i32 {}
impl V for Box<i32> {}
fn a() {
    fn g() -> impl Deref<Target = impl V + Clone> {
        Box::new("t5")
    }
    let t = g();
    println!("{}", t.clone().chars());
}
fn b() {
    fn g() -> impl Deref<Target = impl V + Clone> {
        Box::new(vec![1])
    }
    let t = g();
    println!("{}", t.clone().len());
}
fn c() {
    fn g() -> impl Deref<Target = impl V> {
        Box::new("t5")
    }
    let t = g();
    println!("{}", t.chars());
    println!("{}", (*t).chars());
}
fn d() {
    fn g<T: Deref<Target = U>, U: V + Clone>(t: T) {
        println!("{}", t.clone().len());
        let y = t.clone();
        println!("{}", y.len());
    }
    g(Box::new("a"));
    g(Box::new(vec![1]));
    g(&vec![1]);
    g(Box::new(Box::new(1)));
}
fn main() {
    a();
    b();
    c();
    d();
}
