use std::{ffi::CString, ops::Index};
trait Own { fn index(&mut self, _: std::ops::RangeFull) -> &'static str { "ours" } }
impl Own for CString {}
fn main() { println!("{:?}", CString::new("abc").unwrap().index(..)); }
