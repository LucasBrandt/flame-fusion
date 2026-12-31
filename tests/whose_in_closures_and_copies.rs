use std::ops::*;
#[derive(Clone, Copy, Debug, PartialEq)]
struct A(i32);
#[derive(Clone, Copy, Debug, PartialEq)]
enum E {
    Y(i32),
}
#[derive(Clone, Debug)]
struct L(Vec<A>);
impl Deref for L {
    type Target = Vec<A>;
    fn deref(&self) -> &Vec<A> {
        &self.0
    }
}
static SA: A = A(8);
#[derive(Clone, Debug, PartialEq)]
struct B(i32);
impl Add for B {
    type Output = B;
    fn add(self, o: B) -> B {
        B(self.0 + o.0)
    }
}
trait Q {
    fn to_owned(&self) -> String {
        "Q.to_owned".into()
    }
    fn not(&self) -> String {
        "Q.not".into()
    }
    fn len(&self) -> i32 {
        77
    }
    fn bitand(&self, _: i32) -> i32 {
        78
    }
    fn last(self) -> i32
    where
        Self: Sized,
    {
        79
    }
}
impl Q for A {}
impl Q for B {}
impl Q for &'static A {
    fn not(&self) -> String {
        "Q.not &A".into()
    }
    fn len(&self) -> i32 {
        76
    }
}
impl Q for L {}
impl Q for E {}
impl Q for Vec<A> {}
impl Q for String {}
impl Q for f64 {}
trait R {
    fn sort(&self) -> String {
        "R.sort".into()
    }
    fn clone(&self) -> String {
        "R.clone".into()
    }
    fn sum(&self) -> String {
        "R.sum".into()
    }
}
trait R2 {
    fn sort(self) -> String
    where
        Self: Sized,
    {
        "R2.sort".into()
    }
    fn sum(&mut self) -> String {
        "R2.sum".into()
    }
}
impl R for f64 {}
impl R2 for f64 {}
impl R for i32 {}
impl R for A {}
impl R for [u8; 3] {}
impl R for &'static A {}
fn a() {
    fn g<T: Clone + Add<Output = T> + Q>(t: T, u: T) {
        println!("{:?}", <T as Q>::to_owned(&t));
        println!(
            "{:?}",
            <T as Q>::to_owned(
                &vec![{
                    let z = Clone::clone(&t).add(Clone::clone(&u));
                    z
                }]
                .into_iter()
                .next()
                .unwrap()
            )
        );
    }
    g(B(1), B(2));
    println!("{}", <A as Q>::to_owned(&A(1)));
    println!("{}", Q::to_owned(&A(1)));
}
fn b() {
    fn g() -> impl Deref<Target = impl Q + Clone> {
        Box::new(&SA)
    }
    let t = g();
    println!("{:?}", [Clone::clone(&*t), Clone::clone(&*t)].iter().rev().cloned().next().unwrap().not());
    println!("{}", t.len());
    println!("{}", (*t).len());
}
fn c() {
    let y = 8.5f64;
    println!("{:?}", y.sort());
    let mut y = vec![y].pop().unwrap();
    println!("{:?}", y.sort());
    println!("{:?}", y.sum());
    if let Some(mut y) = Some(vec![2.5f64].into_iter().next().unwrap()) {
        println!("{:?}", y.sum());
    }
}
fn d() {
    trait Z {
        fn z(&mut self);
    }
    impl<T: R> Z for T {
        fn z(&mut self) {
            let t = self;
            println!("{:?}", (|| t.clone())());
            println!("{:?}", t.clone());
        }
    }
    1i32.z();
    [1u8, 2, 3].z();
    A(1).z();
    (&SA).z();
}
fn e() {
    let mut k = 1u8;
    let y = Some(&mut k).unwrap();
    println!("{}", y.not());
    fn f<T: Q>(t: &mut T) {
        println!("{:?}", [&t].iter().map(|y| y.len()).collect::<Vec<_>>());
        println!("{:?}", (&&t).len());
        println!("{:?}", (&t).len());
    }
    f(&mut L(vec![A(1)]));
    f(&mut "a".to_string());
    f(&mut vec![A(1)]);
    f(&mut &SA);
}
fn f() {
    let t = E::Y(3);
    println!("{:?}", [&t].iter().map(|y| y.bitand(5)).collect::<Vec<_>>());
    println!("{:?}", (&&t).bitand(5));
    println!("{:?}", (&t).not());
    println!("{:?}", t.not());
}
fn g() {
    println!("{:?}", <Vec<A>>::last(vec![A(3)]));
    println!("{:?}", Vec::<A>::last(vec![A(3)]));
    println!("{:?}", vec![A(3)].last());
}
fn h() {
    fn g<T>(t: T)
    where
        T: Deref<Target: Q + Clone + Sized>,
    {
        println!("{:?}", vec![t.deref().clone()].first().unwrap().len());
        println!("{:?}", vec![t.clone()].first().unwrap().len());
        let x = t.clone();
        println!("{:?}", x.len());
        println!("{:?}", t.len());
    }
    g(Box::new(E::Y(3)));
    g(Box::new(&SA));
    g(Box::new(A(1)));
    g(Box::new(L(vec![])));
}
fn main() {
    a();
    b();
    c();
    d();
    e();
    f();
    g();
    h();
}
