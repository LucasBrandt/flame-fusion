use std::any::type_name as n;
pub struct Top; struct Life<'a, T>(&'a T); trait Tr<T> { fn t(&self) -> &'static str; }
mod a { pub mod b { use std::any::type_name as n;
  impl super::super::Top { pub fn far(&self) -> &'static str { struct F; n::<F>() } }
  impl super::super::Tr<u8> for super::super::Top { fn t(&self) -> &'static str { struct F; n::<F>() } }
  pub trait Far { fn far(&self) -> &'static str; } } }
mod c { impl super::a::b::Far for u8 { fn far(&self) -> &'static str { struct F; std::any::type_name::<F>() } } }
struct W<T>(T);
impl<T> W<T> { fn m(&self) -> &'static str { enum E {} n::<E>() } }
impl<T> Tr<T> for W<T> { fn t(&self) -> &'static str { enum E {} n::<E>() } }
fn main() {
    println!("{} {}", n::<Life<u8>>(), n::<Option<Life<'static, Life<u8>>>>());
    println!("{} {}", Top.far(), Top.t());
    println!("{}", a::b::Far::far(&1u8));
    println!("{} {}", W(1u8).m(), W(1u8).t());
    fn inner() -> &'static str { struct X; impl X { fn m() -> &'static str { struct Y; n::<Y>() } } X::m() }
    println!("{}", inner());
}
