use std::borrow::Borrow;
use std::ops::Deref;
trait Q {
    fn go(&self) -> String {
        "Q.go".into()
    }
    fn rev(&mut self) -> String {
        "Q.rev".into()
    }
}
#[derive(Clone)]
struct C<T>(T);
#[derive(Clone)]
struct P<T>(T);
impl<T> Deref for P<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
impl<T> Borrow<T> for P<T> {
    fn borrow(&self) -> &T {
        &self.0
    }
}
impl Q for C<i32> {}
impl Q for u8 {}
impl Q for &'static i32 {}
impl Q for C<u8> {}
static SA: i32 = 1;
fn g<U: Q + Clone, T: Borrow<U>>(t: T) {
    let y = Some(t.borrow().clone()).unwrap();
    println!("{:?}", y.go());
}
fn g2<U: Q + Clone, T: Borrow<U>>(t: T) {
    let y = t.borrow().clone();
    println!("{:?}", y.go());
    println!("{:?}", t.borrow().go());
}
fn h<T: Deref<Target: Q + Clone + Sized>>(t: T) {
    println!(
        "{:?}",
        Some(
            (match Some(t.clone()) {
                Some(y) => y,
                None => loop {},
            })
        )
        .map(|mut y| y.rev())
    );
}
fn h2<T: Deref<Target: Q + Clone + Sized>>(t: T) {
    let mut y = t.clone();
    println!("{:?}", y.rev());
    let mut z = Some(t.clone()).unwrap();
    println!("{:?}", z.go());
}
fn a() {
    g(C(1i32));
    g(8u8);
}
fn b() {
    g2(C(1i32));
    g2(8u8);
}
fn c() {
    h(P(C(1i32)));
    h(P(&SA));
    h(P(8u8));
}
fn d() {
    h2(P(C(1i32)));
    h2(P(&SA));
    h2(P(8u8));
}
fn main() {
    a();
    b();
    c();
    d();
}
