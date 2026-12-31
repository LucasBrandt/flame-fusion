#![allow(ambiguous_glob_imports)]
fn private() -> &'static str { "main's private" }
fn near() -> &'static str { "main's near" }
static COUNT: &str = "main's count";
#[allow(non_snake_case)]
fn Closed(x: u8) -> String { format!("closed {x}") }
#[allow(non_snake_case)]
fn Half(x: u8) -> String { format!("half {x}") }
#[allow(non_snake_case)]
fn Braces() -> String { "braces".to_string() }
macro_rules! hidden { () => { "main's hidden" } }
#[derive(Debug)]
struct Part;
mod far_too { pub(super) mod far { pub fn open() -> i32 { 70 } } pub fn open() -> i32 { far::open() + ::far::open() } }

fn main() {
    use far::*;
    println!("{} {} {} {} {} {}", private(), near(), open(), deep(), LIMIT, count());
    println!("{} {} {} {:?}", COUNT, Closed(1), Half(2), Whole(3));
    println!("{} {:?} {:?}", Braces(), Braces { a: 7 }, all());
    let (c, h): (far::Closed, far::Half) = Default::default();
    println!("{:?} {:?} {} {} {}", c, h, hidden!(), told(), shown!());
    { use far::traits::both::*; println!("{} {}", 5u8.say(), here()); }
    { use old::*; println!("{:?} {:?} {:?} {:?}", Part, part(), Entire(1), user::sums()); }
    println!("{:?} {}", old::other::deep_one(), far_too::open());
    println!("{}", far::twice::which());
    { use far_too::*; println!("{}", far::open()); }
}
