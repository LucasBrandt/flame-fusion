trait Foo<T: Default + std::fmt::Debug> { fn foo() -> String { format!("{:?}", T::default()) } fn me(&self) -> String { format!("{:?}!", T::default()) } }
impl Foo<u8> for () {}
fn more() { println!("{}", <()>::foo()); println!("{}", ().me()); }
trait Num<const X: usize> { fn foo() -> usize { X } fn me(&self) -> usize { X + 1 } }
impl Num<3> for u8 {}
fn main() { more(); println!("{:?} {:?} {:?} {}", <E>::A(1), <Al>::A(2), E::b(), <E>::C); println!("{} {} {}", D::Top as u8, D::Mid as i8, D::Low < D::Top); println!("{}", <u8>::foo()); println!("{}", 5u8.me()); }
#[derive(Debug)] enum E { A(i32), B } type Al = E; impl E { const C: i32 = 7; fn b() -> E { <Self>::B } }
#[allow(dead_code)] #[derive(Debug, PartialEq, PartialOrd)] #[repr(u8)] enum D { Top = !0 as u8, Mid = (|_: u8| (), 42).1, Low = 1 }

