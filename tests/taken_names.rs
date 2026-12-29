// Names that Ruby has uses for.
#[derive(Debug, Clone, PartialEq)]
struct Gem { carats: f64 }
#[derive(Debug)]
struct RangeError(i32);
#[derive(Debug)]
enum TypeError { KeyError, Pathname(String) }
#[derive(Debug, Default)]
struct Socket { StringIO: u8 }
#[derive(Debug)] struct Addrinfo;
#[derive(Debug)] struct Timeout<T>(T);
#[derive(Debug)] struct Interrupt; #[derive(Debug)] struct Refinement; #[derive(Debug)] struct RuntimeError; #[derive(Debug)] struct RubyVM;
const ENV: i32 = 4; const ARGV: &str = "args"; const GC: u8 = 1; const DATA: [i32; 2] = [1, 2]; const RUBY_VERSION: &str = "none"; const STDOUT: i32 = 1; const TOPLEVEL_BINDING: i32 = 3;
static STDERR: i32 = 2;
mod Etc { pub fn nprocessors() -> i32 { 3 } pub const IO: i32 = 9; }
trait Warning { fn warn(&self) -> String { "warned".to_string() } }
impl Warning for Gem {}
impl std::fmt::Display for RangeError { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "out of range: {}", self.0) } }
impl std::error::Error for RangeError {}
fn check(i: i32) -> Result<i32, Box<dyn std::error::Error>> { if i > 3 { Err(Box::new(RangeError(i))) } else { Ok(i) } }
static mut stdout: i32 = 4;
fn main() {
    println!("{} {} {}", a::B_C, a_b::C, a::STDIN); unsafe { stdout += 1; println!("{}", *&raw const stdout); }
    println!("{:?} {:?} {:?} {:?}", Gem { carats: 2.5 }, RangeError(3), TypeError::KeyError, TypeError::Pathname("x".into()));
    println!("{:?} {:?} {:?} {:?} {:?} {:?} {:?}", Socket::default(), Addrinfo, Timeout(3), Interrupt, Refinement, RuntimeError, RubyVM);
    println!("{ENV} {ARGV} {GC} {DATA:?} {RUBY_VERSION} {STDOUT} {TOPLEVEL_BINDING} {STDERR} {} {}", Etc::nprocessors(), Etc::IO);
    println!("{} {:?} {}", Gem { carats: 1.0 }.warn(), check(2), check(7).unwrap_err());
}
mod a { pub const B_C: i32 = 10; pub static STDIN: i32 = 5; }
mod a_b { pub const C: i32 = 11; }
#[test] fn t() {}
