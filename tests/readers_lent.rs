use std::io::{self, *};
struct Slow(Vec<u8>, usize);
impl Drop for Slow { fn drop(&mut self) { println!("drop at {}", self.1); } }
impl Read for Slow { fn read(&mut self, b: &mut [u8]) -> io::Result<usize> { let n = (self.0.len() - self.1).min(b.len()).min(2); b[..n].copy_from_slice(&self.0[self.1..self.1 + n]); self.1 += n; Ok(n) } }
fn one<T: Read>(t: T) -> Vec<u8> { let mut v = vec![]; let mut t = t.take(3); t.read_to_end(&mut v).unwrap(); println!("one"); v }
fn main() {
    lent();
    let mut b: Box<dyn BufRead> = Box::new(BufReader::new(Slow(b"ab\ncd\nefgh".to_vec(), 0)));
    { let q = &mut b; println!("{:?}", q.lines().next().unwrap().unwrap()); }
    println!("{:?}", b.by_ref().split(b'\n').next().unwrap().unwrap().len()); println!("{:?}", b.lines().map(|x| x.unwrap()).collect::<Vec<_>>());
    let mut r: Box<dyn Read> = Box::new(Slow(b"abcdefghijklmnopqrstuvwxyz".to_vec(), 0));
    println!("{:?}", one(&mut r)); { let q = &mut r; println!("{:?}", q.take(1).bytes().next()); println!("{:?}", one(q.by_ref())); println!("{:?}", q.by_ref().chain(&b"x"[..]).bytes().next()); }
    r = Box::new(Slow(b"12345".to_vec(), 0)); println!("{:?}", one(&mut *r)); { let mut k = (&mut r).take(1); **k.get_mut() = Slow(b"6789".to_vec(), 0).boxed(); println!("k"); } println!("{:?}", one(r)); println!("end");
}
trait B { fn boxed(self) -> Box<dyn Read>; } impl B for Slow { fn boxed(self) -> Box<dyn Read> { Box::new(self) } }
fn s() -> BufReader<Slow> { BufReader::new(Slow(b"ab\ncd\nefgh".to_vec(), 0)) }
fn a(q: &mut BufReader<Slow>) { println!("a {:?}", q.lines().next().unwrap().unwrap()); println!("{:?}", q.split(b'c').next().unwrap().unwrap()); }
fn b(q: &mut dyn BufRead) { println!("b {:?}", q.lines().next().unwrap().unwrap()); println!("{:?}", q.split(b'c').next().unwrap().unwrap()); }
fn c(q: &mut Box<dyn BufRead>) { println!("c {:?}", q.lines().next().unwrap().unwrap()); println!("{:?}", q.split(b'c').next().unwrap().unwrap()); }
fn d(q: &mut Box<dyn BufRead>) { println!("d {:?}", q.take(1).bytes().next()); println!("{:?}", q.bytes().next()); println!("{:?}", q.chain(&b""[..]).bytes().next()); }
fn e<T: BufRead>(q: &mut T) { println!("e {:?}", q.lines().next().unwrap().unwrap()); }
fn lent() {
    a(&mut s()); b(&mut s()); c(&mut (Box::new(s()) as Box<dyn BufRead>)); d(&mut (Box::new(s()) as Box<dyn BufRead>)); e(&mut s()); e(&mut (Box::new(s()) as Box<dyn BufRead>));
    { println!("{:?}", one(Box::new(Slow(b"12345".to_vec(), 0)))); let mut b: &[u8] = b"12345"; println!("{:?}", one(&mut b)); }
    { let mut r: Box<dyn Read> = Box::new(Slow(b"12345".to_vec(), 0)); println!("{:?}", one(&mut *r)); println!("{:?}", one(&mut r)); println!("{:?}", one(r)); }
}
