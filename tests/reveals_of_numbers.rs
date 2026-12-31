use std::fmt::Display;
trait Foo { type T; fn bar(&self) -> impl Display; fn baz(&self) -> Self::T; fn qux(&self) -> Option<impl Display>; }
impl Foo for i32 { type T = u8; fn bar(&self) -> i32 { *self } fn baz(&self) -> u8 { 9 } fn qux(&self) -> Option<i64> { Some(5) } }
impl Foo for str { type T = u8; fn bar(&self) -> &'static str { "s" } fn baz(&self) -> u8 { 9 } fn qux(&self) -> Option<impl Display> { Some("k") } }
fn main() {
    println!("{}", 42.baz());
    println!("{}", 42i32.bar());
    println!("{}", 42.bar());
    let x = 42;
    println!("{}", x.qux().unwrap());
}
