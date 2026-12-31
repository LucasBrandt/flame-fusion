use std::ops::*;
trait Q {
    fn index(&self, _: usize) -> &'static str {
        "Q"
    }
}
impl Q for [u8; 3] {}
impl Q for u8 {}
impl Q for &'static str {}
impl Q for Vec<u8> {}
impl Q for String {}
trait R {
    fn index(&mut self, _: usize) -> &'static str {
        "R"
    }
}
impl R for [u8; 3] {}
impl R for u8 {}
impl R for &'static str {}
impl R for Vec<u8> {}
struct V<T> {
    t: T,
    v: Vec<T>,
}
impl<T: Q> V<T> {
    fn go(&mut self) {
        println!("{}", (&&self.t).index(0));
        println!("{}", <T as Q>::index(&[&self.v.iter_mut().next().unwrap()][0], 0));
        println!("{}", T::index(&self.v[0], 0));
        println!("{}", self.t.index(0));
        println!("{}", self.v[0].index(0));
    }
}
fn a() {
    V { t: [1u8, 2, 3], v: vec![[1u8, 2, 3]] }.go();
    V { t: 1u8, v: vec![1u8] }.go();
    V { t: "a", v: vec!["b"] }.go();
    V { t: String::new(), v: vec![String::new()] }.go();
}
fn b() {
    fn g<T: Q + Clone>(t: T) {
        let f = |mut x: T| {
            println!("{:?}", (&mut x).index(0));
            println!("{}", (&x).index(0));
        };
        f(t.clone());
        println!("{}", (&&t).index(0));
    }
    g(1u8);
    g([1u8, 2, 3]);
    g("abc");
    g(vec![1u8]);
}
fn c() {
    fn g<T: R + Clone>(t: T) {
        let f = |mut x: T| {
            println!("{:?}", (&mut x).index(0));
            println!("{}", x.index(0));
        };
        f(t.clone());
        let mut u = t.clone();
        let r = &mut u;
        println!("{}", r.index(0));
        println!("{}", R::index(r, 0));
    }
    g(1u8);
    g([1u8, 2, 3]);
    g("abc");
    g(vec![1u8]);
}
fn d() {
    fn g<U: Q, T: IntoIterator<Item = U>>(t: T) {
        for y in t {
            let z = &&y;
            println!("{}", z.index(0));
            {
                let k = (&&y);
                println!("{}", k.index(0));
            }
        }
    }
    g(Some([1u8, 2, 3]));
    g(Some(vec![1u8]));
}
fn main() {
    a();
    b();
    c();
    d();
}
