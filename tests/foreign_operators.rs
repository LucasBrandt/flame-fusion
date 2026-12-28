use std::cmp::Ordering;
struct A(i32); impl PartialEq<i32> for A { fn eq(&self, o: &i32) -> bool { self.0 == *o } } impl PartialOrd<i32> for A { fn partial_cmp(&self, o: &i32) -> Option<Ordering> { self.0.partial_cmp(o) } }
impl PartialEq<A> for i32 { fn eq(&self, o: &A) -> bool { *self == o.0 } }
#[derive(PartialEq)] struct B<T>(T); impl PartialEq<str> for B<String> { fn eq(&self, o: &str) -> bool { self.0 == o } } impl PartialEq<&str> for B<String> { fn eq(&self, o: &&str) -> bool { self.0 == *o } fn ne(&self, _: &&str) -> bool { true } }
struct C<T>(T); impl<T: PartialEq> PartialEq<T> for C<T> { fn eq(&self, o: &T) -> bool { self.0 == *o } fn ne(&self, o: &T) -> bool { println!("cne"); self.0 != *o } }
fn f<T: PartialEq<U>, U>(a: T, b: U) -> (bool, bool) { (a == b, a != b) }
fn main() { println!("{} {} {} {} {}", A(1) == 1, A(1) != 1, A(1) != 2, A(1) < 2, A(1) >= 2); println!("{} {}", 1 == A(1), 1 != A(1)); println!("{:?} {:?}", f(A(1), 1), f(1, A(2)));
 let b = B("x".to_string()); println!("{} {} {} {}", b == *"x", b == *"y", b == "x", b != "x"); println!("{} {}", C(1) == 1, C(1) != 1); println!("{:?}", f(C("a"), "b")); println!("{}", A(1).ne(&1)); println!("{}", A(1).lt(&1)); }
