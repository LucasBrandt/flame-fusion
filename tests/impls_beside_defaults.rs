use std::fmt::Debug;
trait Tr<X> { fn go(&self, x: &X) -> i32; fn stat(x: &X) -> String where Self: Sized { "default".to_string() } fn twice(&self, x: X) -> String { format!("twice{}", self.go(&x)) } }
#[derive(Debug, Clone)] struct A(i32); #[derive(Debug, Clone)] struct C(i32); #[derive(Debug, Clone)] struct W<T>(T);
impl Tr<C> for A { fn go(&self, x: &C) -> i32 { 1 } }
impl Tr<i32> for A { fn go(&self, x: &i32) -> i32 { 2 } fn stat(x: &i32) -> String { "i32".to_string() } fn twice(&self, x: i32) -> String { "own".to_string() } }
impl Tr<u8> for A { fn go(&self, x: &u8) -> i32 { 3 } }
impl<T: Debug> Tr<W<T>> for A { fn go(&self, x: &W<T>) -> i32 { 4 } fn stat(x: &W<T>) -> String { format!("{x:?}") } fn twice(&self, x: W<T>) -> String { "ownW".to_string() } }
impl<T: Debug> Tr<Vec<T>> for A { fn go(&self, x: &Vec<T>) -> i32 { 5 } }
struct L { a: A } impl std::ops::Deref for L { type Target = A; fn deref(&self) -> &A { &self.a } }
fn g<T: Tr<C> + Tr<i32>>(t: &T) -> String { t.twice(C(1)) + &t.twice(1) + &T::stat(&C(1)) + &T::stat(&1) }
fn main() {
    let a = A(1);
    println!("{} {} {} {} {}", A::stat(&C(1)), A::stat(&1), A::stat(&1u8), A::stat(&W(1)), A::stat(&vec![1]));
    println!("{} {} {} {} {}", a.twice(C(1)), a.twice(1), a.twice(1u8), a.twice(W(1)), a.twice(vec![1]));
    println!("{} {} {} {} {}", <A as Tr<C>>::stat(&C(1)), <A as Tr<_>>::stat(&1), <A as Tr<_>>::stat(&1u8), <A as Tr<_>>::stat(&W(1)), <A as Tr<_>>::stat(&vec![1]));
    println!("{} {} {} {} {}", Tr::twice(&a, C(1)), Tr::twice(&a, 1), Tr::twice(&a, 1u8), Tr::twice(&a, W(1)), Tr::twice(&a, vec![1]));
    println!("{} {} {}", Tr::<C>::twice(&a, C(1)), Tr::<i32>::twice(&a, 1), Tr::<u8>::twice(&a, 1));
    let l = L { a: A(1) }; println!("{} {} {}", l.twice(C(1)), l.twice(1), (&&l).twice(1u8)); println!("{}", g(&a));
    let x = C(1); let f = |x| a.twice(x); println!("{}", f(1u8)); let r: &dyn Tr<C> = &a; println!("{}", r.twice(x));
    let k = Default::default(); let _v: Vec<u8> = vec![k]; println!("{}", a.twice(k));
}
