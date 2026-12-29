//# quick-error = "2"
use quick_error::{quick_error, ResultExt};
quick_error! {
    #[derive(Debug)]
    pub enum SomeError {
        Num(err: std::num::ParseIntError) { from() source(err) display("bad number: {}", err) }
        Utf8 { display("utf8") }
        At(file: String, err: std::fmt::Error) { context(f: &'a str, err: std::fmt::Error) -> (f.to_string(), err) display(x) -> ("{x:?} in {file}") }
    }
}
fn num(s: &str) -> Result<i32, SomeError> { Ok(s.parse::<i32>()?) }
fn at() -> Result<(), SomeError> { Err(std::fmt::Error).context("f.txt")?; Ok(()) }
fn main() {
    println!("{:?} {}", num("5"), num("x").unwrap_err());
    println!("{} {}", SomeError::Utf8, std::error::Error::source(&num("").unwrap_err()).is_some());
    println!("{:?}", at());
}
