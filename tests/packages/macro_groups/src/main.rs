#![allow(warnings)]
use pm::see;
macro_rules! e { ($x:expr) => { see!($x) }; ($x:expr , $($r:tt)*) => { see!($x) }; }
macro_rules! s { ($x:stmt) => { see!($x) }; ($x:stmt ; $($r:tt)*) => { see!($x) }; }
macro_rules! m { ($x:meta) => { see!($x) }; }
macro_rules! p { ($p:path) => { e!($p (b)) }; }
macro_rules! p1 { ($p:path) => { e!($p) }; }
macro_rules! p2 { ($p:path) => { s!($p (b)) }; }
macro_rules! p3 { ($p:path) => { m!($p (b)) }; }
macro_rules! f { ($p:expr) => { e!($p (b)) }; }
macro_rules! f1 { ($p:expr) => { s!($p.b) }; }
macro_rules! f2 { ($p:expr) => { e!(#[z] $p) }; }
macro_rules! f3 { ($p:expr) => { s!($p) }; }
macro_rules! f4 { ($p:expr) => { e!($p) }; }
macro_rules! f5 { ($p:expr) => { p4!($p (b) (c)) }; }
macro_rules! p4 { ($p:expr) => { s!($p) }; }
macro_rules! s1 { ($p:stmt) => { s!($p) }; }
macro_rules! s2 { ($p:stmt) => { s!(#[z] $p) }; }
macro_rules! i { ($x:item) => { see!($x) }; }
macro_rules! v { ($v:vis) => { i!($v fn f() {}) }; }
macro_rules! v1 { ($v:vis) => { i!(#[a] $v struct S;) }; }
fn main() {
    println!("{}", v!(pub));
    println!("{}", v!(pub(crate)));
    println!("{}", v1!(pub));
    println!("{}", e!(#[a] x, 1));
    println!("{}", s!(#[a] m!(); 1));
    println!("{}", s!(#[allow(b)] 1; 1));
    println!("{}", s!(#[allow(b)] x + 1; 1));
    println!("{}", s1!(#[allow(b)] 1));
    println!("{}", s2!(#[allow(b)] 1));
    println!("{}", s1!(1));
    println!("{}", s2!(1));
    println!("{}", p!(a::b));
    println!("{}", p!(a));
    println!("{}", p1!(a::b));
    println!("{}", p2!(a::b));
    println!("{}", p3!(a::b));
    println!("{}", f!(a::b));
    println!("{}", f1!(a + b));
    println!("{}", f1!(1));
    println!("{}", f2!(a + b));
    println!("{}", f2!(1));
    println!("{}", f3!(a + b));
    println!("{}", f3!(1));
    println!("{}", f4!(a + b));
    println!("{}", f4!(1));
    println!("{}", f4!(#[a] 1));
    println!("{}", f5!(a + b));
    println!("{}", f5!(a));
}
