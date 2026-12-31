trait Q {
    fn sum(&self) -> String {
        "Q.sum".into()
    }
}
struct A(i32);
static SA: A = A(1);
impl Q for A {
    fn sum(&self) -> String {
        "A.sum".into()
    }
}
impl Q for &'static A {}
impl Q for &'static str {}
impl<T> Q for Box<T> {}
trait R {
    fn sum(&self);
}
impl R for A {
    fn sum(&self) {}
}
fn g(t: &mut dyn Q) {
    println!("{}", t.sum());
}
fn a() {
    g(&mut &SA);
}
fn b() {
    let mut p = &SA;
    g(&mut p);
}
fn c() {
    g(&mut "x");
    let mut s = "a";
    g(&mut s);
}
fn d() {
    let mut p = Box::new(&SA);
    g(&mut *p);
    g(&mut p);
    g(&mut A(1));
}
fn main() {
    a();
    b();
    c();
    d();
}
