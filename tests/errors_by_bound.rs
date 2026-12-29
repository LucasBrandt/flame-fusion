use std::str::FromStr; #[derive(Debug)] struct E(String); impl From<std::num::ParseIntError> for E { fn from(e: std::num::ParseIntError) -> E { E(e.to_string()) } }
trait Cx<T> { fn with(self, s: &str) -> Result<T, String>; } impl<T, X: Into<E>> Cx<T> for Result<T, X> { fn with(self, s: &str) -> Result<T, String> { self.map_err(|e| format!("{s}: {}", e.into().0)) } }
fn go<T: FromStr<Err: Into<E>>>(s: &str) -> Result<T, String> { s.parse::<T>().map_err(Into::into).with("ctx") }
fn go2<T: FromStr<Err: Into<E>>>(s: &str) -> Result<T, String> { s.parse::<T>().map_err(|e| e.into()).with("ctx") }
fn go3<T>(s: &str) -> Result<T, String> where T: FromStr, T::Err: Into<E> { s.parse::<T>().map_err(Into::into).with("ctx") }
fn main() { println!("{:?} {:?} {:?}", go::<i32>("5"), go::<u8>("x"), go2::<u8>("x")); println!("{:?}", go3::<u8>("x")); }
