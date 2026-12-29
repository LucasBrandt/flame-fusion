// One name for a type, a function and a macro, each imported from somewhere else.
mod a { #[derive(Debug)] pub struct Error(pub u8); pub type Result<T, E = Error> = std::result::Result<T, E>; #[allow(non_snake_case)] pub struct twin { pub n: u8 } }
mod b { macro_rules! Error { ($e:expr) => { $e + 1 } } pub(crate) use Error; pub fn twin() -> u8 { 9 } }
use a::{Error, Result};
use b::Error;
use a::twin;
use b::twin;
fn f() -> Result<()> { Err(Error(Error!(3))) }
fn main() { println!("{:?}", f()); let e = Err::<(), Error>(Error(4)).unwrap_err(); println!("{}", e.0); let g: Error = Error(5); println!("{:?} {}", g, Error!(6)); let t = twin { n: twin() }; println!("{}", t.n); }
