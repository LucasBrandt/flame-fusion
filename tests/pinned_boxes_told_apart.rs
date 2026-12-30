use std::pin::Pin;
trait Own { fn new(n: i32) -> Self where Self: Sized; fn get(&self) -> &'static str; fn into_it(self) -> &'static str where Self: Sized; const N: &'static str; }
impl Own for Pin<Box<i32>> { fn new(n: i32) -> Self { println!("pin"); Box::pin(n) } fn get(&self) -> &'static str { "pin" } fn into_it(self) -> &'static str { "pin" } const N: &'static str = "pin"; }
impl Own for Box<i32> { fn new(n: i32) -> Self { println!("box"); Box::new(n) } fn get(&self) -> &'static str { "box" } fn into_it(self) -> &'static str { "box" } const N: &'static str = "box"; }
impl Own for i32 { fn new(n: i32) -> Self { println!("i32"); n } fn get(&self) -> &'static str { "i32" } fn into_it(self) -> &'static str { "i32" } const N: &'static str = "i32"; }
fn names<T: Own>(t: T) { println!("{} {}", Own::get(&t), T::N); let _ = T::new(3); println!("{}", Own::into_it(t)); }
struct W<T>(T);
trait Which { fn which() -> u8; } impl Which for W<Pin<Box<u8>>> { fn which() -> u8 { 1 } } impl Which for W<Box<u8>> { fn which() -> u8 { 2 } } impl Which for W<u8> { fn which() -> u8 { 3 } }
fn which<T>(_: T) -> u8 where W<T>: Which { <W<T> as Which>::which() }
fn main() { names(Box::pin(1)); names(Box::new(1)); names(1); println!("{} {} {}", which(Box::pin(1u8)), which(Box::new(1u8)), which(1u8)); }
