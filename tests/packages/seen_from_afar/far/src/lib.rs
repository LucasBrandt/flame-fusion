// What of this crate does another one see, if it takes all of it?
fn private() -> i32 { 1 }
pub(crate) fn near() -> i32 { 2 }
pub fn open() -> i32 { private() + near() }
pub(crate) mod inner { pub fn deep() -> i32 { 3 } pub const LIMIT: u8 = 4; pub(crate) static COUNT: u8 = 5; }
pub use inner::*;
pub fn count() -> u8 { COUNT }

#[non_exhaustive]
#[derive(Debug, Default)]
pub struct Closed(pub u8);
#[derive(Debug, Default)]
pub struct Half(pub(crate) u8, pub u8);
#[derive(Debug, Default)]
pub struct Whole(pub u8);
#[allow(non_snake_case)]
pub(crate) fn Braces() -> i32 { 6 }
#[derive(Debug)]
pub struct Braces { pub a: u8 }
pub fn all() -> (Closed, Half, i32) { (Closed(1), Half(2, 3), Braces()) }

macro_rules! hidden { () => { "far's" } }
pub(crate) use hidden;
pub fn told() -> &'static str { hidden!() }
#[macro_export]
macro_rules! shown { () => { concat!("shown by ", "far") } }

pub mod traits {
    pub trait Loud { fn say(&self) -> String { "loud".into() } }
    impl Loud for u8 {}
    pub(crate) trait Quiet { fn say(&self) -> String { "quiet".into() } }
    impl Quiet for u8 {}
    pub mod both { pub(crate) use super::Quiet; pub use super::Loud as _; pub fn here() -> String { crate::quietly(3) } }
}
fn quietly(x: u8) -> String { use traits::Quiet; x.say() }
pub mod prelude { pub(crate) use crate::Whole as Part; pub use crate::Whole as Entire; pub fn part() -> Part { Part(9) } }

// An error for this crate, if it said `twice::which`. Others get the first.
pub mod twice {
    mod a { pub fn which() -> i32 { 1 } }
    mod b { pub fn which() -> i32 { 2 } }
    pub use b::*;
    pub use a::*;
}
