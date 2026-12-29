mod hir { #[derive(Debug, Clone)] pub enum Class { Bytes(u8), Unicode(char) } #[derive(Debug)] pub enum Kind { Empty, Class(Class), Look { at: i32 } } pub struct Named { pub x: i32 } pub fn Named(x: i32) -> i32 { x + 100 } }
mod nom { #[derive(Debug)] pub enum Err<E> { Incomplete, Error(E), Failure(E) } pub type IResult<T, E> = Result<T, Err<E>>; }
use hir::{Class, Kind::*, Named};
use nom::{Err, IResult};
trait Ok2 { fn f(&self) {} }
struct Some2;
fn show(k: &hir::Kind) -> String {
    match k { Empty => "empty".into(), Class(Class::Bytes(b)) => format!("bytes {b}"), Class(Class::Unicode(c)) => format!("uni {c}"), Look { at } => format!("look {at}") }
}
fn parse(s: &str) -> IResult<i32, String> {
    if s.is_empty() { return Err(Err::Incomplete); }
    s.parse().map_err(|_| Err::Error(s.to_string()))
}
fn finish(r: IResult<i32, String>) -> Result<i32, String> {
    match r { Ok(x) => Ok(x), Err(Err::Error(e)) | Err(Err::Failure(e)) => Err(e), Err(Err::Incomplete) => Err("more".into()) }
}
fn main() {
    println!("{} {} {} {}", show(&Empty), show(&Class(Class::Bytes(3))), show(&Class(Class::Unicode('x'))), show(&Look { at: 2 }));
    println!("{:?} {:?} {:?}", finish(parse("")), finish(parse("x")), finish(parse("7")));
    { enum Err { None } let r: Result<i32, Err> = Err(Err::None); println!("{}", r.is_err()); }
    println!("{} {}", Named { x: 1 }.x, Named(1));
    let width = 7; let f = 5; let prec = 2;
    println!("[{f:0width$}] [{f:00$}] [{:01$}] [{:0>1$}] [{:+0width$.prec$}] [{:.*}] [{:0>w0$}]", 4, 6, 1.5, 3, 2.0, 9, w0 = 4);
}
