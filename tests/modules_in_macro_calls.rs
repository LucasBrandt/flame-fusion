// What a macro is given in a function may look like modules, or like the beginning of some.
macro_rules! count { ($($t:tt)*) => { 0usize $(+ { let _ = stringify!($t); 1 })* } }
macro_rules! items { ($($t:item)*) => { $($t)* } }
fn real() -> i32 { mod inner { pub mod deep { pub fn one() -> i32 { 1 } } } inner::deep::one() }
fn words() -> usize {
    count! { mod rules { pub mod visible { use super::super::Rule; #( #rules )* } #skip } #[macro_export] macro_rules! }
}
fn made() -> i32 {
    items! { mod a { pub mod b { pub fn two() -> i32 { 2 } } pub fn three() -> i32 { b::two() + 1 } } }
    a::b::two() + a::three()
}
fn not(b: bool) -> bool { return !{ mod c { pub fn yes(b: bool) -> bool { b } } c::yes(b) }; }
fn main() {
    println!("{} {} {} {}", real(), words(), made(), not(true));
    println!("{}", stringify!(mod visible { #( #x )* }));
}
#[allow(dead_code)]
fn more() -> usize { count! { mod other; pub(crate) mod others; # mod } }
