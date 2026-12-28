#[derive(Debug)] pub enum Err<E> { Incomplete(usize), Error(E), Failure(E) }
mod inner { use super::Err; pub fn f(n: i32) -> Result<i32, Err<String>> { match n { 0 => Err(Err::Incomplete(1)), 1 => Err(Err::Error("e".into())), 2 => std::result::Result::Err(Err::Failure("f".to_string())), _ => Ok(n) } }
 pub fn g(n: i32) -> Result<i32, Err<String>> { match f(n) { Err(Err::Error(e)) => Err(Err::Error(e + "!")), Err(e) => Err(e), Ok(x) => Ok(x + f(3)?) } } }
fn main() { for i in 0..4 { println!("{:?}", inner::g(i)); } if let Err(crate::Err::Incomplete(n)) = inner::f(0) { println!("{}", n); } }
