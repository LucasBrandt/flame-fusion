// A macro crate reached through a plain `use` of it, and items that pass through several macros, as in rstest_reuse.
#[allow(clippy::single_component_path_imports)]
use mm;
mod inner { use mm::{apply, template}; #[template] fn all() {} #[apply(all)] pub fn go() -> u8 { 5 } }
mod other { mm::merge! { x, pub fn f() -> u8 { 1 } } crate::mm::merge! { x, pub fn g() -> u8 { 1 } } }
fn main() { println!("{} {} {}", inner::go(), other::f(), other::g()); }
