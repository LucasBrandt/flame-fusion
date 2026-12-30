use std::fmt::Write as _;
use std::io::{Read, Write, BufRead, Seek, SeekFrom};
use std::hash::Hasher;
use std::iter::*;
#[derive(Clone, Copy, Debug, PartialEq)]
enum E { A(u8), B, C { n: u8 } }
impl E { fn step(&mut self) -> u8 { *self = match *self { E::A(0) => E::B, E::A(n) => E::A(n - 1), E::B => E::C { n: 1 }, E::C { n } => E::C { n: n + 1 } }; match self { E::A(n) => *n, E::B => 100, E::C { n } => *n } } }
impl Iterator for E { type Item = u8; fn next(&mut self) -> Option<u8> { let n = self.step(); if n == 3 { None } else { Some(n) } } }
impl DoubleEndedIterator for E { fn next_back(&mut self) -> Option<u8> { Some(self.step() + 50) } }
impl std::fmt::Display for E { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "<{}>", match self { E::A(n) => *n, _ => 9 }) } }
impl std::error::Error for E {}
impl Read for E { fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> { let n = self.step(); if n == 3 || b.is_empty() { return Ok(0) } b[0] = n % 26 + 65; Ok(1) } }
impl Write for E { fn write(&mut self, b: &[u8]) -> std::io::Result<usize> { self.step(); Ok(b.len()) } fn flush(&mut self) -> std::io::Result<()> { *self = E::B; Ok(()) } }
impl Hasher for E { fn write(&mut self, b: &[u8]) { for _ in b { self.step(); } } fn finish(&self) -> u64 { match self { E::A(n) => *n as u64, E::B => 7, E::C { n } => *n as u64 + 1000 } } }
impl Seek for E { fn seek(&mut self, _: SeekFrom) -> std::io::Result<u64> { Ok(self.step() as u64) } }
#[derive(Debug)]
struct W(E);
enum T { Short(String), Gone }
impl std::fmt::Write for T { fn write_str(&mut self, s: &str) -> std::fmt::Result { let whole = match self { T::Short(t) => t.clone() + s, T::Gone => return Err(std::fmt::Error) }; *self = if whole.len() > 6 { T::Gone } else { T::Short(whole) }; Ok(()) } }
fn main() {
    println!("iterator");
    let mut b: Box<dyn Iterator<Item = u8>> = Box::new(E::A(2));
    println!("{:?} {:?} {:?}", b.next(), b.next(), b.next());
    println!("{:?}", b.collect::<Vec<_>>());
    let mut e = E::A(2);
    { let d: &mut dyn Iterator<Item = u8> = &mut e; println!("{:?} {:?}", d.next(), d.take(1).collect::<Vec<_>>()); }
    println!("{:?}", e);
    { let mut d: Box<dyn DoubleEndedIterator<Item = u8>> = Box::new(e); println!("{:?} {:?}", d.next(), d.next_back()); }
    println!("error");
    let r: Box<dyn std::error::Error> = Box::new(E::A(4)); println!("{} {:?} {:?}", r, r, r.downcast_ref::<E>());
    let r: Result<(), Box<dyn std::error::Error>> = Err(E::B.into()); println!("{:?}", r);
    println!("any");
    let mut a: Box<dyn std::any::Any> = Box::new(E::A(4)); if let Some(e) = a.downcast_mut::<E>() { e.step(); } println!("{:?}", a.downcast_ref::<E>());
    println!("read");
    let mut e = E::A(2);
    { let d: &mut dyn Read = &mut e; let mut v = [0; 3]; println!("{:?} {:?}", d.read(&mut v), v); let mut s = String::new(); d.read_to_string(&mut s).unwrap(); println!("{:?}", s); }
    println!("{:?}", e);
    let mut d: Box<dyn Read> = Box::new(E::B); let mut s = Vec::new(); d.read_to_end(&mut s).unwrap(); println!("{:?}", s);
    println!("write");
    { let d: &mut dyn Write = &mut e; write!(d, "a{}", 1).unwrap(); d.write_all(b"xyz").unwrap(); }
    println!("{:?}", e);
    let mut d: Box<dyn Write> = Box::new(E::A(5)); d.flush().unwrap(); println!("{:?}", d.write(b"abc").unwrap());
    println!("seek");
    { let d: &mut dyn Seek = &mut e; println!("{:?}", d.seek(SeekFrom::Start(1)).unwrap()); }
    println!("{:?}", e);
    println!("hasher");
    let mut d: Box<dyn Hasher> = Box::new(E::A(3)); d.write(b"ab"); println!("{}", d.finish()); d.write_u8(3); println!("{}", d.finish());
    { let d: &mut dyn Hasher = &mut e; d.write_u16(3); } println!("{:?}", e);
    println!("fmt write");
    let mut t = T::Short(String::new());
    { let d: &mut dyn std::fmt::Write = &mut t; println!("{:?} {:?}", d.write_str("abc"), write!(d, "{}", 4)); d.write_char('x').unwrap(); }
    if let T::Short(s) = &t { println!("{}", s); }
    println!("{:?}", { let d: &mut dyn std::fmt::Write = &mut t; let _ = d.write_str("long enough"); d.write_str("more") });
    let mut d: Box<dyn std::fmt::Write> = Box::new(T::Gone); println!("{:?}", d.write_str("a"));
    println!("display");
    let d: Box<dyn std::fmt::Display> = Box::new(E::A(1)); println!("{d} {}", d.to_string());
    let d: &dyn std::fmt::Debug = &E::C { n: 1 }; println!("{d:?} {d:#?}");
    let d: &dyn ToString = &E::A(1); println!("{}", d.to_string());
    let mut o: Option<Box<dyn Iterator<Item = u8>>> = Some(Box::new(E::A(1))); println!("{:?}", o.as_mut().map(|x| x.next())); println!("{:?}", o.unwrap().next());
}
