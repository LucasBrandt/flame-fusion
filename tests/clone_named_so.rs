trait Q {
    fn last(&self) -> String {
        "Q.last".into()
    }
}
trait R {
    fn clone(&self) -> String {
        "R.clone".into()
    }
}
#[derive(Clone)]
struct C<T>(T);
impl Q for C<i32> {}
impl R for C<i32> {
    fn clone(&self) -> String {
        "R.clone C".into()
    }
}
impl Q for u8 {}
impl R for u8 {
    fn clone(&self) -> String {
        "R.clone u8".into()
    }
}
impl Q for Box<u8> {}
impl R for Box<u8> {}
fn a() {
    fn g() -> Box<impl Q + Clone> {
        Box::new(C(1))
    }
    let t = g();
    println!("{}", t.clone().last());
    println!("{}", Some(t.clone()).map(|y| y.last()).unwrap());
    println!("{}", Clone::clone(&t).last());
}
fn b<T: Q + Clone>(t: Box<T>) {
    println!("{}", t.clone().last());
    println!("{}", (*t).clone().last());
}
fn main() {
    a();
    b(Box::new(1u8));
    b(Box::new(Box::new(1u8)));
    b(Box::new(C(1i32)));
}
