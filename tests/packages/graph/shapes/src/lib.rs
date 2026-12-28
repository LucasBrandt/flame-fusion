//! A no_std library with macros, private helpers and re-exports.
#![no_std]
extern crate alloc;

use alloc::string::String;
use core::fmt;

#[macro_use]
mod macros;
#[cfg(feature = "solid")]
pub mod solid;
#[cfg(feature = "flat")]
compile_error!("flat was not asked for");

pub use self::inner::{Point, Point as Dot};

mod inner {
    use super::*;

    #[derive(Debug, Clone, PartialEq)]
    pub struct Point {
        pub x: i32,
        pub y: i32,
        #[cfg(feature = "flat")]
        pub flat: Missing<u8, u8>,
    }

    impl fmt::Display for Point {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "<{}, {}>", self.x, self.y)
        }
    }

    pub(crate) fn label(p: &Point) -> String {
        let mut s = String::from("point ");
        s.push_str(&helper(p.x));
        s
    }
}

fn helper(n: i32) -> String {
    alloc::format!("#{}", n)
}

pub fn describe(p: &Point) -> String {
    inner::label(p)
}

/// Uses a private function of this crate from wherever it is expanded.
#[macro_export]
macro_rules! point {
    ($x:expr, $y:expr) => {
        $crate::Point { x: $x, y: $y }
    };
    ($x:expr) => {
        $crate::point!($x, $crate::__private::ZERO)
    };
}

#[doc(hidden)]
pub mod __private {
    pub const ZERO: i32 = 0;
}

getters! {
    /// The answer.
    pub fn answer -> 42;
    fn hidden -> 7;
}

pub fn sum() -> i32 {
    answer() + hidden()
}
