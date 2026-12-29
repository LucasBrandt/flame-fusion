mod lib { mod core { pub use std::*; } pub use self::core::{fmt, str, cmp}; pub use self::core::fmt::Error as FE; }
use lib::fmt::{self, Write};
struct Buf<'a> { b: &'a mut [u8], n: usize }
impl<'a> Write for Buf<'a> { fn write_str(&mut self, s: &str) -> fmt::Result {
    if self.n + s.len() > self.b.len() { Err(fmt::Error) } else { self.b[self.n..self.n + s.len()].copy_from_slice(s.as_bytes()); self.n += s.len(); Ok(()) } } }
fn main() { let mut a = [0u8; 4]; let mut b = Buf { b: &mut a, n: 0 }; println!("{:?} {:?}", write!(b, "{}", 123), write!(b, "{}", 45)); println!("{:?}", lib::str::from_utf8(&b.b[..b.n]));
  let e: fmt::Error = lib::FE; println!("{:?} {}", e, e == fmt::Error); }
