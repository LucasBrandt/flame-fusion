use std::fmt::{self, Arguments, Write};
fn s(a: Arguments) { println!("{:?} {}", a.as_str(), a); let mut l = L(vec![]); l.write_fmt(a).unwrap(); println!("{:?}", l.0); }
struct L(Vec<String>);
impl Write for L { fn write_str(&mut self, s: &str) -> fmt::Result { self.0.push(s.into()); Ok(()) } }
macro_rules! ex { ($e:expr) => { format_args!("a{}", $e) } }
macro_rules! li { ($e:literal) => { format_args!("a{}", $e) } }
macro_rules! block { () => {{ "b" }} }
macro_rules! plain { () => { "b" } }
macro_rules! fa { ($($t:tt)*) => { format_args!($($t)*) } }
struct D(&'static str);
use std::hint::black_box;
impl fmt::Display for D { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { print!("[{}]", self.0); f.pad(self.0) } }
impl fmt::Debug for D { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { print!("[?{}]", self.0); f.pad(self.0) } }
fn d(s: &'static str) -> D { print!("({s})"); D(s) }
fn main() {
    s(ex!("b")); s(ex!(3)); s(ex!(-3)); s(ex!({ "b" })); s(ex!(("b"))); s(ex!(format_args!("b")));
    s(li!("b")); s(li!(-3)); s(li!(true));
    s(ex!(block!())); s(ex!(plain!())); s(ex!(fa!("k{}", 1)));
    s(format_args!("a{}", block!())); s(format_args!("a{}", plain!())); s(format_args!("a{}", fa!("k{}", 1)));
    s(format_args!("{1}{0}", d("x"), format_args!("<{}{}>", d("y"), d("z"))));
    s(format_args!("{1:>5}{0:>5}", d("x"), format_args!("<{:3}{:?}>", d("y"), d("z"))));
    s(format_args!("{1:?}{0:1$}", 1, 3));
    s(format_args!("{0}{0}", format_args!("<{}>", d("y"))));
    s(format_args!("{0:?}{0}", format_args!("<{}>", d("y"))));
    s(format_args!("{:?}{}", { format_args!("<>") }, 1));
    s(format_args!("{:#?}", format_args!("<{:?}>", Some(1))));
    s(format_args!("{:?}", format_args!("<{:#?}>", Some(1))));
    s(format_args!("{0}{1}{0}", 1, d("p")));
    s(format_args!("{a}{b}{a}", a = 1, b = format_args!("{}", d("p"))));
    let w = 9;
    s(format_args!("{:w$}{}", 1, format_args!("{:w$}{0}{x}", d("p"), x = "l")));
    println!("a{}b{}", format_args!("{}", d("1")), format_args!("{}", d("2")));
    let t = format!("a{}b{}", format_args!("{}", d("1")), format_args!("{}", d("2")));
    println!("{t}");
    s(format_args!("a{}", &&"b")); s(format_args!("a{}", &mut "b")); s(format_args!("a{}", &(("b")))); s(format_args!("a{}", &mut 5));
    s(format_args!("{}", 'c')); s(format_args!("{}", "")); s(format_args!("{}{}", "", d("e")));
    s(format_args!("a{}", file!().len())); s(format_args!("a{}", column!()));
    s(format_args!("a{}", cfg!(unix)));
    s(format_args!("a{}", module_path!()));
    s(format_args!("a{}", option_env!("NOPE").is_none()));
    s(format_args!("{:?}", "b")); s(format_args!("{:.1}", "bcd")); s(format_args!("{:}", "bcd"));
    s(format_args!("{:.*}", 2, "bcd"));s(format_args!("{}{0}{:.*}", 1, 2, "bcd"));
    s(format_args!("a\n{}", concat!("b", 'c', 1, 2.0, true)));
}
