// refused: `index` of `std::CString` is std's method here, not that of the program's trait, and Verneuil has not learned it yet
use std::{ffi::CString, ops::Index};
trait Own { fn index(&mut self, _: std::ops::RangeFull) -> &'static str { "ours" } }
impl Own for CString {}
fn main() { println!("{:?}", CString::new("abc").unwrap().index(..)); }
