use std::ops::*;
trait Q {
    fn go(&self) -> String;
    fn us(&mut self) -> String;
    fn iter(&self) -> String {
        format!("Q.iter {}", std::any::type_name::<Self>())
    }
    fn swap(&self, _: usize) -> String {
        format!("Q.swap {}", std::any::type_name::<Self>())
    }
}
trait R {
    fn go(&self) -> String {
        format!("R.go {}", std::any::type_name::<Self>())
    }
    fn clone(&self) -> String {
        format!("R.clone {}", std::any::type_name::<Self>())
    }
    fn iter(&self) -> String {
        format!("R.iter {}", std::any::type_name::<Self>())
    }
    fn swap(&self, _: usize) -> String {
        format!("R.swap {}", std::any::type_name::<Self>())
    }
    fn deref(&self) -> String {
        format!("R.deref {}", std::any::type_name::<Self>())
    }
}
#[derive(Clone, Copy, Debug, Default)]
struct A(u8);
#[derive(Debug, Clone)]
struct P<T>(T);
impl A {
    fn us(&mut self) -> String {
        "OWN us".into()
    }
}
#[derive(Clone, Copy, Debug)]
struct M(u8);
impl Default for M {
    fn default() -> M {
        M(9)
    }
}
macro_rules! im { ($($t:ty)*) => { $(impl Q for $t { fn go(&self) -> String { format!("Q.go {:?}", self) } fn us(&mut self) -> String { format!("Q.us {:?}", self) } } impl R for $t { })* } }
im!(A M P<A> P<bool> P<i32> i32 bool String &'static str Box<A> Vec<A>);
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
trait H {
    type X: Q + Clone;
    fn x(&self) -> Self::X;
    fn xr(&self) -> &Self::X;
}
impl<T: Q + Clone> H for Option<T> {
    type X = T;
    fn x(&self) -> T {
        Clone::clone(self.as_ref().unwrap())
    }
    fn xr(&self) -> &T {
        self.as_ref().unwrap()
    }
}
fn same<T>(t: &T) -> &T {
    t
}
fn a<T: Q + Default + Clone>(_: T) {
    println!("{}", <T as Default>::default().clone().go());
    println!("{}", T::default().go());
    println!("{}", (|| <T as Default>::default())().iter());
}
fn b<T: Q + Clone>(t: T) {
    println!("{}", Box::new(t.clone()).iter());
    println!("{}", Box::new(t.clone()).go());
    println!("{}", vec![t.clone()].iter().map(|x| x.iter()).collect::<String>());
}
fn c<T: Q>(mut t: &mut T) {
    println!("{}", <T as Q>::us(&mut (&mut t)));
    println!("{}", <T as Q>::go(&&t));
    println!("{}", <T as Q>::go(&same(&t)));
    println!("{}", T::us(&mut (&mut t)));
    println!("{}", Q::us(t));
    let y: &T = &t;
    println!("{}", y.go());
    println!(
        "{}",
        {
            let y: &T = &t;
            y
        }
        .iter()
    );
}
fn d(mut t: &mut A) {
    println!("{}", <A as Q>::us(&mut (&mut t)));
    println!("{}", <A as Q>::go(&&t));
    println!("{}", <A as Q>::go(&same(&t)));
    let y: &A = &t;
    println!("{}", Q::go(y));
}
fn e<T: H>(t: T) {
    println!("{}", H::x(&t).go());
    println!("{}", H::x(&t).clone().iter());
    println!("{}", T::xr(&t).iter());
    println!("{}", <T as H>::x(&t).iter());
    println!("{}", Some(H::x(&t)).map(|x| x.iter()).unwrap());
}
fn f<T: DerefMut<Target: Q + Clone + Sized>>(t: T) {
    println!("{}", (&t.deref()).swap(0));
    println!("{}", (&(*t)).swap(0));
    println!("{}", (*t).clone().swap(0));
    println!("{}", (&&&*t).go());
}
fn g<U: Q + Clone, T: Deref<Target = U> + Clone>(t: T) {
    println!("{}", t.go());
    println!("{}", (&t).iter());
    println!("{}", t.clone().iter());
    println!("{}", Some(t.clone()).unwrap_or(t.clone()).swap(0));
    let y = t.clone();
    println!("{}", y.go());
}
fn h(mut t: &mut &str) {
    let y: &&str = &t;
    println!("{}", y);
    fn k(x: &&str) {
        println!("{}", x);
    }
    k(&t);
    k(&&t);
    fn m(x: &mut &str) {
        *x = "new";
    }
    m(&mut t);
    m(&mut &mut t);
    println!("{}", t);
}
fn i(mut t: &mut u8) {
    fn k(x: &u8) {
        println!("{}", x);
    }
    k(&t);
    k(&&t);
    fn m(x: &mut u8) {
        *x += 1;
    }
    m(&mut t);
    m(&mut &mut t);
    println!("{}", t);
    let y: &u8 = &t;
    println!("{}", y);
    let z: &u8 = same(&t);
    println!("{}", z);
}
fn main() {
    println!("a");
    a(A(1));
    a(M(1));
    println!("b");
    b(A(1));
    b("z");
    println!("c");
    c(&mut A(1));
    c(&mut 2);
    c(&mut "x");
    c(&mut String::from("y"));
    c(&mut true);
    println!("d");
    d(&mut A(1));
    println!("e");
    e(Some(A(1)));
    e(Some("x"));
    e(Some(Box::new(A(1))));
    println!("f");
    f(P(A(1)));
    f(P(3));
    f(Box::new("x"));
    f(Box::new(A(3)));
    println!("g");
    g(P(A(1)));
    g(Box::new(A(1)));
    g(&A(1));
    g(P(4));
    println!("h");
    h(&mut "h");
    println!("i");
    i(&mut 7);
}
