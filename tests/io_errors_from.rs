// exit: 3
// What becomes an io::Error, and functions that return an impl of one of std's traits.
use std::io; use std::ffi::CString;
fn nul() -> io::Result<()> { let _c = CString::new("a\0b")?; Ok(()) }
fn g() -> io::Result<()> { let mut v: Vec<u8> = vec![]; v.try_reserve(usize::MAX)?; Ok(()) }
fn w() -> impl io::Write { Vec::new() } fn r<'a>(s: &'a [u8]) -> impl io::BufRead + 'a { s }
fn e(x: bool) -> impl std::error::Error { let _ = x; io::Error::other("oh") }
fn it() -> impl std::hash::Hasher + Default { std::hash::DefaultHasher::new() }
fn main() -> impl std::process::Termination { use io::{Read, Write, BufRead}; use std::hash::Hasher; println!("{:?} {:?} {}", g(), nul(), nul().unwrap_err()); let mut a = w(); println!("{:?}", a.write(b"abc")); let mut s = String::new(); println!("{:?}", r(b"a\nb").read_line(&mut s)); println!("{s:?} {}", std::mem::size_of_val(&w())); println!("{}", e(true)); let mut h = it(); h.write(b"x"); println!("{}", h.finish()); std::process::ExitCode::from(3) }
