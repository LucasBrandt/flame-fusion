#[derive(Debug, Clone)]
struct A(i32);
impl Default for A {
    fn default() -> A {
        A(50)
    }
}
impl A {
    fn pow(&self) -> &'static str {
        "OWN"
    }
}
trait Q {
    fn pow(&self) -> &'static str {
        "Q"
    }
}
impl Q for Box<A> {}
impl Q for A {}
fn g<T: Default + Q + Clone>() {
    let y = T::default();
    println!("{}", y.pow());
    println!("{}", T::default().pow());
    println!("{}", <T as Default>::default().clone().pow());
    println!("{}", Some(T::default()).map(|x| x.pow()).unwrap());
}
fn main() {
    g::<Box<A>>();
    g::<A>();
    h::<Box<A>>();
    h::<Box<Box<i32>>>();
    h::<Box<B>>();
    h::<Box<str>>();
    h::<Box<[u8]>>();
    h::<Vec<Box<A>>>();
    h::<A>();
}
#[derive(Default, Debug)]
struct S<T>(T);
impl Default for Box<B> {
    fn default() -> Self {
        Box::new(B(3))
    }
}
#[derive(Debug)]
struct B(i32);
fn h<T: Default + std::fmt::Debug>() {
    println!("{:?}", T::default());
    println!("{:?}", <T as Default>::default());
    let v: Vec<T> = (0..2).map(|_| T::default()).collect();
    println!("{:?}", v);
    let w = std::iter::repeat_with(T::default).take(1).collect::<Vec<_>>();
    println!("{:?}", w);
}
