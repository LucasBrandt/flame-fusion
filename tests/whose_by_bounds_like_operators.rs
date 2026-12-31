use std::ops::*;
trait Q {
    fn add(&self, n: i32) -> String {
        format!("Q.add {n}")
    }
    fn neg(&self) -> String {
        "Q.neg".into()
    }
    fn index(&self, _: usize) -> i32 {
        77
    }
    fn eq(&self, _: i32) -> i32 {
        78
    }
    fn cmp(&mut self, _: i32) -> i32 {
        79
    }
    fn partial_cmp(&self, _: i32) -> i32 {
        80
    }
    fn to_owned(&mut self) -> i32 {
        81
    }
    fn hash(&self) -> i32 {
        82
    }
    fn deref(&self) -> i32 {
        83
    }
    fn not(&self) -> i32 {
        84
    }
    fn mul(self, _: i32) -> i32
    where
        Self: Sized,
    {
        85
    }
}
impl Q for i32 {}
impl Q for f64 {}
impl Q for bool {}
impl Q for Vec<i32> {}
impl Q for String {}
fn a() {
    fn g<T: Q>(t: &T) {
        println!("{} {} {}", t.index(0), t.eq(1), t.partial_cmp(0));
        println!("{} {}", t.hash(), t.not());
    }
    g(&3);
    g(&true);
    g(&vec![1]);
    g(&"a".to_string());
}
fn b() {
    fn g<T: Q>(mut t: T) {
        let r = &mut t;
        println!("{} {} {}", r.index(0), r.eq(1), r.partial_cmp(0));
        println!("{} {} {} {}", r.hash(), r.not(), r.cmp(1), r.neg());
        println!("{}", t.mul(1));
    }
    g(3);
    g(true);
    g(vec![1]);
    g("a".to_string());
}
fn c() {
    fn g<'a, T: Copy + 'a>(t: &'a T, u: &'a T) -> T
    where
        &'a T: Add<&'a T, Output = T>,
    {
        t.add(u)
    }
    println!("{} {}", g(&3, &4), g(&2.5, &1.0));
    fn h<T: Add<T, Output = T> + Copy>(t: &T) -> T {
        t.add(*t)
    }
    println!("{}", h(&4));
    fn k<T: Q + Add<T, Output = T> + Copy>(t: T) {
        t.add(t);
        let r = &t;
        println!("{}", r.add(3));
    }
    k(4);
    k(2.5);
}
fn d() {
    fn g<T: Q>(t: &&T, l: &[T]) {
        println!("{} {}", t.add(1), l[0].add(1));
        for x in l {
            println!("{} {}", x.neg(), x.add(2));
        }
        println!("{:?}", l.iter().map(|x| x.add(0)).collect::<Vec<_>>());
    }
    g(&&3, &[1, 2]);
    g(&&2.5, &[1.0]);
    g(&&"a".to_string(), &["b".to_string()]);
}
fn main() {
    a();
    b();
    c();
    d();
}
