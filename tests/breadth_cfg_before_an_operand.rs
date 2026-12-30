macro_rules! sel { (@cfg ; $ex:expr) => { }; (@cfg $p:meta; $ex:expr) => { #[cfg($p)] $ex }; (a: $($m:meta)?) => { sel! { @cfg $($m)?; if true { return 7; } } #[cfg(all())] sel! { @cfg ; if true { return 7; } } }; }
fn f(x: i32) -> i32 { sel! { a: windows } let y = x + 1; let z = y; z }
fn g(x: i32) -> i32 { sel! { a: unix } let y = x + 1; y }
fn h(x: i32) -> i32 { sel! { a: } let y = x + 1; y }
fn main() { println!("{} {} {}", f(1), g(2), h(3)); }
