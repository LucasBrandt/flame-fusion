trait Q {
    fn sum(&self) -> String {
        "Q.sum".into()
    }
    fn inc(&mut self) {}
}
impl Q for Option<i32> {
    fn inc(&mut self) {
        *self = None;
    }
}
impl Q for i32 {
    fn inc(&mut self) {
        *self += 1;
    }
    fn sum(&self) -> String {
        format!("{}", self)
    }
}
impl Q for Vec<i32> {}
fn g(t: &mut dyn Q) {
    let y = [&t][0];
    println!("{}", y.sum());
    let y = (&{
        let z = [&t][0];
        z
    });
    println!("{:?}", y.sum());
    t.inc();
}
fn h(t: &mut dyn Q) {
    let y = &t;
    println!("{}", y.sum());
    let z = &y;
    println!("{}", z.sum());
    let l = [z];
    println!("{}", l[0].sum());
}
fn a() {
    let mut o = Some(8i32);
    g(&mut o);
    println!("{:?}", o);
    h(&mut o);
}
fn b() {
    let mut o = 8i32;
    g(&mut o);
    println!("{:?}", o);
    h(&mut o);
}
fn c() {
    g(&mut Some(3));
    g(&mut 3);
    g(&mut vec![1]);
    h(&mut Some(3));
    h(&mut 3);
    h(&mut vec![1]);
}
fn main() {
    a();
    b();
    c();
}
