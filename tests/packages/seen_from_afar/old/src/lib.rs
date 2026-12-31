extern crate far;
mod own { pub fn open() -> i32 { 50 } pub(in own) fn shut() -> i32 { 51 } pub fn both() -> i32 { open() + shut() } }
fn shut() -> i32 { 52 }
pub mod user { use own::*; use super::shut; pub fn sums() -> (i32, i32, i32) { (open(), both(), shut()) } }
pub mod other { use far::*; use own::*; pub fn deep_one() -> (i32, i32) { (deep(), both()) } }
pub use far::prelude::*;
