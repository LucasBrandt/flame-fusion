trait Q {
    fn pow(&self, _: u32) -> String {
        "Q.pow".into()
    }
    fn rev(&mut self) -> String {
        "Q.rev".into()
    }
    fn own(&self) -> i32 {
        1
    }
}
trait V {
    fn go(&self) -> i32 {
        5
    }
}
impl<T: Q + ?Sized> V for T {}
impl Q for i32 {}
#[derive(Clone)]
struct A(i32);
impl A {
    fn pow(&self, _: u32) -> i32 {
        9
    }
}
impl Q for A {}
impl<T> Q for Box<T> {}
impl Q for std::rc::Rc<A> {
    fn pow(&self, _: u32) -> String {
        "Rc.pow".into()
    }
}
fn same<T>(x: &T) -> &T {
    x
}
fn a() {
    fn g(t: &Box<dyn Q>) {
        println!("{:?}", [&t][0].pow(2));
        println!("{:?}", (&t).pow(2));
        println!("{:?}", t.pow(2));
    }
    g(&(Box::new(Box::new(A(3))) as Box<dyn Q>));
    g(&(Box::new(A(3)) as Box<dyn Q>));
    g(&(Box::new(1) as Box<dyn Q>));
}
fn b() {
    fn g(t: &dyn Q) {
        println!("{:?}", same(&t).pow(1));
        println!(
            "{:?}",
            {
                let z = same(&t);
                z
            }
            .pow(1)
        );
    }
    g(&std::rc::Rc::new(A(4)));
    g(&Box::new(A(5)));
    g(&5i32);
    g(&A(1));
}
fn c() {
    fn g(t: impl Q + Clone) {
        println!("{:?}", (&t as &dyn Q).pow(1));
    }
    g(Box::new(A(7)));
    g(A(1));
    g(1);
    g(std::rc::Rc::new(A(4)));
}
fn d() {
    fn g(t: &mut dyn Q) {
        let y = (&{
            let z = [&t][0];
            z
        });
        println!("{:?}", y.pow(1));
        println!("{:?}", [&t][0].pow(1));
    }
    g(&mut 8i32);
    g(&mut A(1));
    g(&mut Box::new(1));
}
fn e() {
    fn g(t: &dyn Q) {
        println!("{:?}", [t][0].pow(2));
        println!("{:?}", [&t].iter().map(|y| y.pow(1)).collect::<Vec<_>>());
        println!("{:?}", Some(&t).unwrap().pow(1));
        println!("{}", t.go());
    }
    g(&5i32);
    g(&A(1));
    g(&Box::new(A(1)));
}
fn f() {
    fn g(mut t: Box<dyn Q>) {
        println!("{:?}", [&t][0].pow(2));
        println!("{:?}", same(&t).pow(1));
        println!("{:?}", [&mut t][0].rev());
        println!("{:?}", (&mut t).rev());
    }
    g(Box::new(1));
    g(Box::new(A(1)));
    g(Box::new(Box::new(A(1))));
}
fn main() {
    a();
    b();
    c();
    d();
    e();
    f();
}
