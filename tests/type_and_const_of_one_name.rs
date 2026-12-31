// Two imports, one of a constant and one of a type with its name.
#[allow(non_upper_case_globals)]
pub mod bar { #[derive(Debug)] pub struct Foo { pub bar: Bar } #[derive(Debug)] pub struct Bar(pub char); }
#[allow(non_upper_case_globals)]
pub mod x { use crate::bar; pub const Foo: bar::Bar = bar::Bar('a'); }
pub fn warning() -> bar::Foo { use bar::*; use x::Foo; Foo { bar: Foo } }
mod t { pub type Name = u8; } mod v { #[allow(non_snake_case)] pub fn Name() -> t2::Name { 3 } use super::t as t2; }
use t::Name; use v::*;
fn main() { println!("{:?}", warning()); let n: Name = 4; println!("{}", n); }
