// Several `impl Into<Result<T, E>>` for one type of the program's: which one is meant says what the T is, also for a number.
#[derive(Debug, Clone, PartialEq)]
enum R { I(i64), S(String), F(f32), List(Vec<R>) }
use R::*;
#[derive(Debug, PartialEq)]
struct Bad;
#[derive(Debug, PartialEq)]
struct Wrap<T>(T);
impl Into<Result<R, Bad>> for R { fn into(self) -> Result<R, Bad> { Ok(self) } }
impl Into<Result<i64, Bad>> for R { fn into(self) -> Result<i64, Bad> { match self { I(b) => Ok(b), _ => Err(Bad) } } }
impl Into<Result<f32, Bad>> for R { fn into(self) -> Result<f32, Bad> { match self { F(b) => Ok(b), _ => Err(Bad) } } }
impl Into<Option<String>> for R { fn into(self) -> Option<String> { match self { S(b) => Some(b), _ => None } } }
impl Into<Wrap<u8>> for R { fn into(self) -> Wrap<u8> { match self { I(b) => Wrap(b as u8), _ => Wrap(0) } } }
impl Into<Wrap<char>> for R { fn into(self) -> Wrap<char> { Wrap('r') } }
fn one<T>(v: &R) -> Result<T, Bad> where R: Into<Result<T, Bad>> { v.clone().into() }
fn opt<T>(v: &R) -> Option<T> where R: Into<Option<T>> { v.clone().into() }
fn wrap<T, V: Into<Wrap<T>>>(v: V) -> Wrap<T> { v.into() }
fn all<T>(v: R) -> Result<Vec<T>, Bad> where R: Into<Result<T, Bad>> {
    match v { List(v) => v.iter().cloned().map(|e| e.into()).collect(), _ => Err(Bad) }
}
fn show<T: std::fmt::Debug>(t: T) -> String { format!("{:?} {}", t, std::any::type_name::<T>()) }
fn main() {
    println!("{}", one(&I(3)) == Ok(3));
    println!("{}", one(&F(3.5)) == Ok(3.5));
    println!("{}", one(&F(3.5)) == Ok(F(3.5)));
    println!("{}", one(&I(1 << 40)).map(|n: i64| n >> 38).unwrap());
    let r: Result<_, Bad> = I(1 << 33).into();
    assert_eq!(r, Ok(8589934592));
    println!("{}", show::<Option<String>>(opt(&S("x".to_string()))));
    println!("{}", wrap(I(300)) == Wrap(44));
    println!("{}", wrap(I(300)) == Wrap('r'));
    let r = all(List(vec![I(1), I(1 << 40)]));
    assert_eq!(r, Ok(vec![1, 1 << 40]));
}
