use std::error::Error;
use std::fmt;
use std::io;
#[derive(Debug)] enum AppErr { Io(io::Error), Parse { line: usize, source: std::num::ParseIntError }, Other(Box<dyn Error + Send + Sync>) }
impl fmt::Display for AppErr { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { match self { AppErr::Io(e) => write!(f, "io: {e}"), AppErr::Parse { line, .. } => write!(f, "line {line}"), AppErr::Other(e) => write!(f, "other: {}", e) } } }
impl Error for AppErr { fn source(&self) -> Option<&(dyn Error + 'static)> { match self { AppErr::Io(e) => Some(e), AppErr::Parse { source, .. } => Some(source), AppErr::Other(e) => Some(&**e) } } }
impl From<io::Error> for AppErr { fn from(e: io::Error) -> Self { AppErr::Io(e) } }
fn chain(e: &dyn Error) -> String { let mut s = e.to_string(); let mut c = e.source(); while let Some(x) = c { s += " <- "; s += &x.to_string(); c = x.source(); } s }
fn a(n: i32) -> Result<i32, Box<dyn Error>> {
    match n { 0 => Err("plain".into()), 1 => Err(Box::new(AppErr::from(io::Error::from(io::ErrorKind::NotFound)))), 2 => { "x".parse::<i32>()?; Ok(1) }
      3 => Err(AppErr::Parse { line: 7, source: "".parse::<i32>().unwrap_err() })?, 4 => Err(format!("fmt {n}"))?, 5 => Err(Box::new(io::Error::new(io::ErrorKind::Other, AppErr::Other("deep".into())))), 6 => { std::str::from_utf8(&[0xff])?; Ok(0) }
      7 => Err(fmt::Error.into()), 8 => { "1.x".parse::<f64>()?; Ok(3) }, _ => Ok(n) }
}
fn main() {
    for i in 0..10 { match a(i) {
        Ok(n) => println!("ok {n}"),
        Err(e) => { println!("{i} {e} | {e:?} | {}", chain(&*e));
            if let Some(x) = e.downcast_ref::<AppErr>() { println!("  app {x}"); }
            println!("  {} {} {}", e.is::<io::Error>(), e.is::<std::num::ParseIntError>(), 1);
            match e.downcast::<io::Error>() { Ok(x) => { println!("  io {:?} {:?}", x.kind(), x.get_ref().map(|r| r.to_string())); match x.downcast::<AppErr>() { Ok(a) => println!("  in {a:?}"), Err(e) => println!("  no {e}") } } Err(e) => println!("  back {e}") } }
    } }
    let v: Vec<Box<dyn Error + Send + Sync>> = vec!["a".into(), String::from("b").into(), Box::new(fmt::Error)]; println!("{v:?}");
}
