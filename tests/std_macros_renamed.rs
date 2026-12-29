mod m { #[macro_export] macro_rules! _noop { ($($t:expr),*) => { { let _ = ($(&$t),*); } }; } pub mod log { pub use std::eprintln as error; pub use std::println as warn; pub use crate::_noop as info; } pub fn f(x: i32) { log::warn!("w {x}"); log::info!(x, 2); crate::m::log::warn!("again {}", x + 1); use self::log::warn as w; w!("third"); } }
fn main() { m::f(4); m::log::warn!("out"); }
