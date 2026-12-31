trait Q {
    fn last(&self) -> String;
    fn take(&self, _: u32) -> String {
        "Q.take".into()
    }
}
impl Q for A {
    fn last(&self) -> String {
        "A".into()
    }
    fn take(&self, _: u32) -> String {
        "A.take".into()
    }
}
struct A(i32);
impl Q for Box<A> {
    fn last(&self) -> String {
        "Box".into()
    }
}
impl Q for i32 {
    fn last(&self) -> String {
        "i32".into()
    }
}
fn g(t: &dyn Q) {
    println!("{} {}", t.last(), t.take(1));
}
fn a() {
    g(&Box::new(A(1)));
}
fn b() {
    g(&A(1));
}
fn c() {
    g(&1);
}
fn main() {
    a();
    b();
    c();
}
trait R {
    fn take(&self, _: u32) -> i32;
}
impl R for Box<A> {
    fn take(&self, _: u32) -> i32 {
        1
    }
}
impl R for i32 {
    fn take(&self, _: u32) -> i32 {
        1
    }
}
