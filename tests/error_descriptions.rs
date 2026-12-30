#![allow(deprecated)]
use std::error::Error;
#[derive(Debug)] struct E; impl std::fmt::Display for E { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "E") } } impl Error for E { fn description(&self) -> &str { "mine" } }
#[derive(Debug)] struct F; impl std::fmt::Display for F { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "F") } } impl Error for F {}
fn say(e: &dyn Error) { println!("{} / {}", e, e.description()); }
struct Case { description: Option<u8> } // no error, only a field of that name
fn main() {
    let c = Case { description: Some(1) }; println!("{:?}", c.description.map(|d| d + 1));
    let b: Box<dyn Error> = "abc".into(); say(&*b); println!("{}", b.description());
    let b: Box<dyn Error + Send + Sync> = String::from("abc").into(); println!("{}", b.description());
    let g = G { description: "field".to_string(), source: 1 }; say(&g); println!("{} {} {}", g.description(), g.description, Error::source(&g).is_none()); fn same<E: Error>(e: E) { println!("{}", e.description()); } same(G { description: "g".into(), source: 1 }); same(E); say(&H::A { description: 1 }); println!("{}", H::A { description: 1 }.description());    say(&E); say(&F); say(&"x".parse::<i32>().unwrap_err()); say(&std::env::var("SURELY_NOT_THERE").unwrap_err()); say(&std::io::Error::new(std::io::ErrorKind::Other, "io")); say(&"x".parse::<f32>().unwrap_err());
    println!("{}", E.description()); println!("{}", F.description()); println!("{}", std::env::var("SURELY_NOT_THERE").unwrap_err().description());
    say(&std::fmt::Error); say(&"x".parse::<bool>().unwrap_err());
}
#[derive(Debug)] struct G { description: String, source: u8 } impl std::fmt::Display for G { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "G{}{}", self.description, self.source) } } impl Error for G {}
#[derive(Debug)] enum H { A { description: u8 } } impl std::fmt::Display for H { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "H") } } impl Error for H {}
