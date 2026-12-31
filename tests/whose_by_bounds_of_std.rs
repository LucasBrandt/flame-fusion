use std::fmt::Debug;
use std::ops::*;
trait Q {
    fn go(&self) -> String;
    fn len(&self) -> String;
    fn us(&mut self) -> String;
}
trait R {
    fn clone(&self) -> String;
    fn deref(&self) -> String;
    fn add(&self, _: i32) -> String;
    fn next(&mut self) -> String;
}
trait D {
    fn deref(&self) -> String {
        format!("D.deref {}", std::any::type_name::<Self>())
    }
    fn to_string(&self) -> String {
        format!("D.to_string {}", std::any::type_name::<Self>())
    }
}
#[derive(Clone, Copy, Debug)]
struct A(u8);
#[derive(Debug, Clone)]
struct P<T>(T);
impl A {
    fn us(&mut self) -> String {
        "OWN us".into()
    }
}
macro_rules! im { ($($t:ty)*) => { $(impl Q for $t { fn go(&self) -> String { format!("Q.go {}", std::any::type_name::<Self>()) } fn len(&self) -> String { format!("Q.len {}", std::any::type_name::<Self>()) } fn us(&mut self) -> String { format!("Q.us {}", std::any::type_name::<Self>()) } } impl R for $t { fn clone(&self) -> String { format!("R.clone {}", std::any::type_name::<Self>()) } fn deref(&self) -> String { format!("R.deref {}", std::any::type_name::<Self>()) } fn add(&self, _: i32) -> String { format!("R.add {}", std::any::type_name::<Self>()) } fn next(&mut self) -> String { format!("R.next {}", std::any::type_name::<Self>()) } } impl D for $t {})* } }
im!(A P<A> P<bool> P<i32> i32 bool String &'static str Box<A>);
impl<T> Deref for P<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
impl<T> DerefMut for P<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.0
    }
}
impl<T> AsRef<T> for P<T> {
    fn as_ref(&self) -> &T {
        &self.0
    }
}
impl Add for A {
    type Output = A;
    fn add(self, o: A) -> A {
        o
    }
}
fn a<T: DerefMut<Target: Q + Sized>>(t: T) {
    println!("{}", (&t.deref()).go());
    println!("{}", t.deref().go());
}
fn b<U: Q + Clone, T: AsRef<U>>(t: T) {
    println!("{}", t.as_ref().clone().go());
    println!("{}", (|x: U| x)(t.as_ref().clone()).go());
}
fn c<T: Q + Clone>(mut t: T) {
    let r = &mut t;
    println!("{}", r.clone().go());
    println!("{}", vec![r.clone()][0].go());
    println!("{}", Some(r.clone()).unwrap_or(r.clone()).len());
    println!("{}", (&mut (&mut t)).us());
    println!("{}", <T as Q>::us(&mut (&mut t)));
}
fn d<T: Q + Default + Clone>(_: T) {
    println!("{}", (|| <T as Default>::default().clone())().go());
    println!("{}", T::default().clone().len());
}
fn e(t: impl Deref<Target = impl Q + Clone>) {
    println!("{}", t.clone().go());
    println!("{}", Box::new(t.clone()).len());
    println!("{}", t.len());
}
fn f<T: Deref>(t: T)
where
    T::Target: Q + Clone + Sized,
{
    println!("{}", t.deref().clone().len());
}
fn g<T: Q + Clone + Debug + Add<Output = T>>(t: T) {
    println!("{}", t.clone().add(t.clone()).clone().len());
    println!("{}", (t.clone() + t.clone()).len());
    println!("{}", vec![t.clone().add(t.clone())].first().unwrap().len());
}
fn h<U: Q, T: Deref<Target = U> + D>(t: T) {
    println!("{}", (&t).go());
    println!("{}", t.us2());
}
trait Us {
    fn us2(&self) -> String {
        "us2".into()
    }
}
impl<T> Us for T {}
fn i<T: D + Clone>(t: T) {
    println!("{}", D::deref(&t));
    println!("{}", t.deref());
    println!("{}", t.clone().deref());
    println!("{}", <T as D>::deref(&&t));
    println!("{}", [t.clone()][0].deref());
    println!("{}", t.to_string());
    println!(
        "{}",
        {
            let y: &T = &t;
            y
        }
        .to_string()
    );
}
fn j<U: Q, T: Deref<Target = U> + D>(t: T) {
    println!("{}", t.go());
    println!("{}", t.len());
    println!("{}", D::deref(&t));
}
fn k<T: D>(t: &mut T) {
    println!("{}", <T as D>::deref(&t));
    println!("{}", D::deref(t));
}
fn main() {
    println!("a");
    a(P(A(1)));
    a(P(5));
    println!("b");
    b(P(A(1)));
    println!("c");
    c(A(1));
    c(1);
    c("x");
    println!("d");
    d(1);
    d(String::new());
    println!("e");
    e(P(A(1)));
    e(P(4));
    e(Box::new(A(2)));
    println!("f");
    f(P(A(1)));
    f(Box::new(P(4)));
    f(Box::new("x"));
    println!("g");
    g(A(1));
    g(3);
    println!("h");
    h(P(A(1)));
    h(Box::new(A(1)));
    println!("i");
    i(A(1));
    i("s");
    i(String::new());
    i(P(true));
    i(Box::new(A(2)));
    println!("j");
    j(P(A(1)));
    println!("k");
    k(&mut A(1));
    k(&mut "z");
    k(&mut String::new());
    k(&mut P(1));
}
