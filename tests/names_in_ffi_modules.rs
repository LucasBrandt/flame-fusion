use std::ffi::os_str::{OsStr, OsString};
use std::ffi::c_str::{CStr, CString, NulError, FromBytesUntilNulError};
use std::os::macos::fs::MetadataExt;
use std::thread::Result;
fn n() -> std::result::Result<CString, NulError> { CString::new("a\0b") }
fn u(b: &[u8]) -> std::result::Result<&CStr, FromBytesUntilNulError> { CStr::from_bytes_until_nul(b) }
fn r() -> Result<i32> { std::thread::spawn(|| 3).join() }
fn main() {
  let mut s = OsString::new(); s.push("abc"); let o: &OsStr = OsStr::new("abc"); println!("{:?} {}", s, s == o);
  println!("{:?} {:?} {:?}", n(), u(b"ab\0c"), u(b"ab"));
  println!("{:?}", r().unwrap());
  let m = std::fs::metadata("/").unwrap(); println!("{} {}", m.st_uid(), m.st_mode() & 0o170000 == 0o040000);
}
