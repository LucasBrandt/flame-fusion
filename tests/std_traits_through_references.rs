use std::collections::hash_map::DefaultHasher;
use std::error::Error;
use std::fmt;
use std::hash::*;
use std::io::{BufRead, Read, Write};
use std::path::*;
#[derive(Debug)]
struct A(Vec<u8>, String);
impl AsRef<[u8]> for A {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}
impl AsMut<[u8]> for A {
    fn as_mut(&mut self) -> &mut [u8] {
        &mut self.0
    }
}
impl AsRef<str> for A {
    fn as_ref(&self) -> &str {
        &self.1
    }
}
impl fmt::Display for A {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "A!{}", self.1)
    }
}
impl Error for A {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&fmt::Error)
    }
}
impl Hash for A {
    fn hash<H: Hasher>(&self, h: &mut H) {
        h.write_u8(7);
    }
}
impl PartialEq for A {
    fn eq(&self, o: &A) -> bool {
        self.0.len() == o.0.len()
    }
}
impl Eq for A {}
impl PartialOrd for A {
    fn partial_cmp(&self, o: &A) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for A {
    fn cmp(&self, o: &A) -> std::cmp::Ordering {
        o.0.len().cmp(&self.0.len())
    }
}
fn a<T: AsRef<[u8]>>(t: T) -> usize {
    t.as_ref().len()
}
fn b<T: AsRef<str>>(t: &T) -> usize {
    t.as_ref().len()
}
fn c<T: AsMut<[u8]>>(mut t: T) {
    t.as_mut()[0] += 1;
}
fn d<T: AsRef<str> + AsRef<[u8]>>(t: T) -> String {
    let s: &str = t.as_ref();
    let b: &[u8] = t.as_ref();
    format!("{} {:?}", s, b)
}
fn e<T: Error>(t: T) -> String {
    format!("{} {}", t.source().is_some(), t.to_string())
}
fn h<T: Hash>(t: T) -> u64 {
    let mut h = DefaultHasher::new();
    t.hash(&mut h);
    h.finish()
}
fn o<T: Ord>(x: T, y: T) -> String {
    format!("{:?} {} {:?} {}", x.cmp(&y), x == y, x.partial_cmp(&y), x.lt(&y))
}
fn m<T: Ord>(x: T, y: T) -> T {
    x.max(y)
}
struct F(u8);
impl Read for F {
    fn read(&mut self, b: &mut [u8]) -> std::io::Result<usize> {
        if self.0 == 0 || b.is_empty() {
            return Ok(0);
        }
        self.0 -= 1;
        b[0] = 65;
        Ok(1)
    }
}
impl Write for F {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.0 += b.len() as u8;
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.0 = 100;
        Ok(())
    }
}
fn r<T: Read>(mut t: T) -> String {
    let mut b = [0; 2];
    let n = t.read(&mut b).unwrap();
    let mut s = String::new();
    let k = t.read_to_string(&mut s).unwrap();
    format!("{n} {k} {s}")
}
fn w<T: Write>(mut t: T) {
    t.write_all(b"abc").unwrap();
    write!(t, "{}", 12).unwrap();
}
fn w2<T: Write>(t: &mut T) {
    t.write(b"ab").unwrap();
    t.flush().unwrap();
}
fn l<T: BufRead>(mut t: T) -> String {
    let mut s = String::new();
    t.read_line(&mut s).unwrap();
    s + &t.lines().map(|x| x.unwrap()).collect::<Vec<_>>().join("|")
}
fn main() {
    let mut x = A(vec![1, 2], "héy".into());
    let y = A(vec![1], "z".into());
    println!("{} {} {} {}", a(&x), a(&&x), b(&&x), b(&x));
    c(&mut x);
    c(&mut &mut x);
    println!("{:?} {}", x, d(&x));
    println!("{} {} {}", e(&x), e(Box::new(A(vec![], "b".into()))), h(&x) == h(&&y));
    println!("{} {}", o(&x, &y), m(&x, &y));
    let mut f = F(3);
    println!("{}", r(&mut f));
    w(&mut f);
    println!("{}", f.0);
    w(&mut &mut f);
    println!("{}", f.0);
    w2(&mut &mut f);
    println!("{}", f.0);
    println!("{}", r(Box::new(F(4))));
    println!("{} {}", l(&b"q\nw\ne"[..]), l(&mut &b"q\nw\ne"[..]));
}
