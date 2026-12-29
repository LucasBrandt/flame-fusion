use std::cmp::Ordering;
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)] struct A(i32); #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)] enum B { X(A), Y }
impl PartialEq<B> for A { fn eq(&self, o: &B) -> bool { print!("[eqB]"); match o { B::X(a) => self.eq(a), _ => false } } }
impl PartialOrd<B> for A { fn partial_cmp(&self, o: &B) -> Option<Ordering> { print!("[cmpB]"); match o { B::X(a) => self.partial_cmp(a), _ => None } } }
fn main() { let (a, b) = (A(1), A(2)); println!("{} {} {}", a.eq(&b), a.eq(&B::X(a)), a.ne(&B::Y)); println!("{:?} {:?}", a.partial_cmp(&b), a.partial_cmp(&B::X(b))); println!("{} {} {}", a.lt(&b), a.lt(&B::X(b)), a < B::Y); println!("{} {}", A::eq(&a, &b), PartialOrd::partial_cmp(&a, &b) == Some(Ordering::Less)); println!("{:?}", <A as PartialOrd<B>>::partial_cmp(&a, &B::X(a))); }
