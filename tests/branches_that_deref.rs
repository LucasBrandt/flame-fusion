// Branches that end in references of different kinds, of which one leads to the other: that is the type of them all.
use std::sync::Arc; use std::rc::Rc; use std::borrow::Cow;
fn a(o: &Option<Arc<str>>) -> &'static str {
    let c = match &o { Some(opt) => opt, None => "none" };
    if c != "none" { match c { "x" => "ex", _ => "other" } } else { "equal" }
}
fn b(o: &Option<String>) -> usize { let c = match o { Some(s) => s, None => "none" }; if c == "none" { 0 } else { c.len() } }
fn b2(o: &Option<String>) -> usize { let c = match o { None => "none", Some(s) => s }; if c == "none" { 0 } else { c.len() } }
fn c(o: &Option<Box<str>>) -> usize { let c = if let Some(s) = o { s } else { "none" }; if c == "none" { 0 } else { c.len() } }
fn d(o: &Option<Vec<u8>>) -> usize { let c: &[u8] = match o { Some(s) => s, None => &[] }; c.len() }
fn e(o: Option<&Rc<String>>) -> usize { let c: &str = match o { Some(s) => s, None => "none" }; if c == "none" { 0 } else { c.len() } }
fn f(o: &Option<Cow<'static, str>>) -> usize { let c = match o { Some(s) => s, None => "none" }; if c == "none" { 0 } else { c.len() } }
fn g(o: &Option<Rc<Vec<u8>>>) -> usize { let c: &[u8] = match o { Some(s) => s, None => &[1, 2] }; if c == [1, 2] { 0 } else { c.len() } }
fn main() { more();
    println!("{} {} {}", a(&None), a(&Some("x".into())), a(&Some("y".into())));
    println!("{} {}", b(&None), b(&Some("x".into()))); println!("{} {}", b2(&None), b2(&Some("x".into())));
    println!("{} {}", c(&None), c(&Some("x".into()))); println!("{} {}", d(&None), d(&Some(vec![1])));
    println!("{} {}", e(None), e(Some(&Rc::new("x".into())))); println!("{} {}", f(&None), f(&Some("x".into())));
    println!("{} {}", g(&None), g(&Some(Rc::new(vec![1]))));
}
struct Own(String); impl std::ops::Deref for Own { type Target = str; fn deref(&self) -> &str { &self.0[1..] } }
fn h(o: &Option<Own>, p: bool) -> &str { let c = match o { Some(s) if p => { s } Some(s) => if s.len() > 1 { s } else { s }, None => "none" }; if c == "none" { "equal" } else { c } }
fn i(o: &Option<Arc<str>>) -> usize { let c = if let Some(s) = o { s } else { "none" }; if c == "none" { 0 } else { c.len() } }
fn j(o: &Option<Rc<Vec<u8>>>, v: &[u8]) -> usize { let c = match o { Some(s) => s, None => v }; c.iter().map(|x| *x as usize).sum() }
fn k(n: &Rc<String>, m: &str, q: u8) -> String { let c = match q { 0 => n, 1 => "lit", 2 => m, _ => n }; c.to_uppercase() }
fn more() {
    println!("{} {} {} {}", h(&None, true), h(&Some(Own("ab".into())), true), h(&Some(Own("abc".into())), false), i(&None) + i(&Some("xyz".into())));
    println!("{} {}", j(&None, &[1, 2]), j(&Some(Rc::new(vec![7])), &[]));
    let n = Rc::new("name".to_string()); for q in 0..4 { println!("{}", k(&n, "m", q)); }
}
