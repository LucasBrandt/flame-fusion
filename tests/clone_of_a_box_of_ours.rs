trait Q {
    fn last(&self) -> String {
        "Q.last".into()
    }
}
#[derive(Clone, Copy, Debug)]
struct C<T>(T);
impl Q for C<i32> {}
impl<T> C<T> {
    fn clone(&self) -> String {
        "OWN".into()
    }
}
fn a() {
    fn g() -> Box<impl Q + Clone> {
        Box::new(C(8))
    }
    let t = g();
    println!("{:?}", t.clone().last());
}
fn b<T: Q + Clone>(t: Box<T>) {
    println!("{:?}", t.clone().last());
}
fn c<T: Q + Clone>(t: &T) {
    println!("{:?}", t.clone().last());
}
fn d<T: Q + Clone>(t: &&T) {
    println!("{:?}", t.clone().clone().last());
}
fn e(t: Box<C<i32>>) {
    println!("{:?}", t.clone().last());
}
fn main() {
    a();
    b(Box::new(C(8)));
    c(&C(8));
    d(&&C(8));
    e(Box::new(C(8)));
    more();
}
trait R {
    fn clone(&self) -> String {
        "R".into()
    }
}
struct N(i32);
impl N {
    fn clone(&self) -> String {
        "N".into()
    }
}
impl R for D {}
#[derive(Clone, Debug)]
struct D(i32);
struct M(i32);
impl R for M {}
pub fn more() {
    println!("{:?}", Box::new(N(1)).clone());
    println!("{:?}", Box::new(D(1)).clone());
    println!("{:?}", Box::new(M(1)).clone());
    println!("{:?}", (&Box::new(D(1))).clone());
    println!("{:?}", Box::new(Box::new(C(1))).clone());
    println!("{:?}", (*Box::new(C(1))).clone());
}
