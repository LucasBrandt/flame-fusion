use std::error::Error as _;
use thiserror::Error;
#[derive(Error, Debug)]
#[error("low level: {code}")]
struct Low { code: i32 }
#[derive(Error, Debug)]
enum E {
    #[error("io trouble")]
    Io(#[from] std::io::Error),
    #[error("bad header (expected {expected:?}, found {found:?})")]
    Header { expected: String, found: String },
    #[error("wrapped {0}")]
    Wrap(#[source] Low),
    #[error(transparent)]
    Parse(#[from] std::num::ParseIntError),
    #[error("tuple {0} and {1:>5} max {max}", max = i32::MAX)]
    Tuple(u8, &'static str),
    #[error("unit")]
    Unit,
}
#[derive(Error, Debug)]
#[error("generic {inner}")]
struct G<T: std::error::Error + 'static> { #[source] inner: T }
fn parse(s: &str) -> Result<i32, E> { let n: i32 = s.parse()?; if n < 0 { return Err(E::Wrap(Low { code: n })); } Ok(n) }
fn main() {
    println!("{:?}", parse("12"));
    for r in [parse("x"), parse("-3"), Err(E::Header { expected: "a".into(), found: "b".into() }), Err(E::Tuple(1, "z")), Err(E::Unit)] {
        let e = r.unwrap_err();
        println!("{} | {:?} | source: {:?}", e, e, e.source().map(|s| s.to_string()));
    }
    let e: E = std::io::Error::new(std::io::ErrorKind::Other, "disk").into();
    println!("{} {}", e, e.source().unwrap());
    let g = G { inner: Low { code: 7 } };
    println!("{g} {}", g.source().unwrap());
}
