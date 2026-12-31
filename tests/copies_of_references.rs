trait V {
    fn mu(&mut self) -> String;
    fn ty(&self) -> &'static str {
        std::any::type_name::<Self>()
    }
}
impl V for &'static str {
    fn mu(&mut self) -> String {
        *self = "new";
        format!("mu {}", self)
    }
}
fn a() {
    let u = "a";
    let z = &u;
    let mut w = z.clone();
    println!("{} {}", w.ty(), w.mu());
}
fn b() {
    let u = "a";
    let mut w = {
        let z = &u;
        z
    }
    .clone();
    println!("{} {}", w.ty(), w.mu());
}
fn c() {
    let f = |x: &&'static str| x.clone();
    let mut w = f(&"b");
    println!("{}", w.mu());
}
fn d() {
    let f = |x: &&'static str| x.clone();
    println!("{}", f(&"b").mu());
}
fn e() {
    let u = "a";
    let z = &u;
    println!("{}", z.clone().mu());
}
fn f() {
    let u = "a";
    println!("{}", (&u).clone().mu());
}
fn g() {
    let u = "a";
    let mut r = &u;
    let mut c = std::cell::Cell::new(1);
    let mut m = &mut c;
    let k = (&m).clone();
    k.set(5);
    println!("{:?}", c);
    let mut v = vec![1];
    let mut w = &mut v;
    let mut l = (&w).clone().len();
    println!("{} {:?}", l, (&w).clone());
}
fn main() {
    a();
    b();
    c();
    d();
    e();
    f();
    g();
}
