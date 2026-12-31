// A type whose own methods are called like everything that operators, loops, derives and macros use.
use std::ops::*; use std::fmt::{self, Write as _}; use std::io::{self, Read as _, Write as _}; use std::collections::*; use std::borrow::Borrow; use std::iter::*; use std::str::FromStr;
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, PartialOrd, Ord)] struct Holder { n: N, v: Vec<N>, o: Option<Box<N>> }
struct N(i32);
impl N {
    fn fmt(&self) -> i32 { 1 } fn clone(&self) -> i32 { 2 } fn default() -> i32 { 3 } fn eq(&self) -> i32 { 4 } fn hash(&self) -> i32 { 5 } fn cmp(&self) -> i32 { 6 } fn partial_cmp(&self) -> i32 { 7 }
    fn drop(&mut self) -> i32 { 8 } fn deref(&self) -> i32 { 9 } fn deref_mut(&mut self) -> i32 { 10 } fn index(&self) -> i32 { 11 } fn add(&self) -> i32 { 12 } fn neg(&self) -> i32 { 13 } fn add_assign(&mut self) -> i32 { 14 } fn not(&self) -> i32 { 15 }
    fn from_str(_: &str) -> i32 { 16 } fn borrow(&self) -> i32 { 17 } fn index_mut(&mut self) -> i32 { 18 } fn sum(&self) -> i32 { 19 }
}
impl fmt::Debug for N { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "N!{}", self.0) } }
impl Clone for N { fn clone(&self) -> N { N(self.0 + 100) } }
impl Default for N { fn default() -> N { N(-7) } }
impl PartialEq for N { fn eq(&self, o: &N) -> bool { self.0 % 10 == o.0 % 10 } } impl Eq for N {}
impl std::hash::Hash for N { fn hash<H: std::hash::Hasher>(&self, h: &mut H) { (self.0 % 10).hash(h) } }
impl PartialOrd for N { fn partial_cmp(&self, o: &N) -> Option<std::cmp::Ordering> { Some(Ord::cmp(self, o)) } } impl Ord for N { fn cmp(&self, o: &N) -> std::cmp::Ordering { o.0.cmp(&self.0) } }
impl Drop for N { fn drop(&mut self) { print!("d{} ", self.0) } }
impl Deref for N { type Target = i32; fn deref(&self) -> &i32 { &self.0 } } impl DerefMut for N { fn deref_mut(&mut self) -> &mut i32 { &mut self.0 } }
impl Index<u8> for N { type Output = i32; fn index(&self, _: u8) -> &i32 { &self.0 } } impl IndexMut<u8> for N { fn index_mut(&mut self, _: u8) -> &mut i32 { &mut self.0 } }
impl Add for &N { type Output = i32; fn add(self, o: &N) -> i32 { self.0 + o.0 } } impl AddAssign<i32> for N { fn add_assign(&mut self, o: i32) { self.0 += o } } impl Neg for &N { type Output = i32; fn neg(self) -> i32 { -self.0 } } impl Not for &N { type Output = bool; fn not(self) -> bool { self.0 == 0 } }
impl FromStr for N { type Err = std::num::ParseIntError; fn from_str(s: &str) -> Result<N, Self::Err> { s.parse().map(N) } }
impl Borrow<i32> for N { fn borrow(&self) -> &i32 { &self.0 } }
impl<'a> Sum<&'a N> for N { fn sum<I: Iterator<Item = &'a N>>(i: I) -> N { N(i.map(|n| n.0).sum()) } }
struct It(i32); impl It { fn next(&self) -> i32 { -1 } fn into_iter(&self) -> i32 { -2 } fn size_hint(&self) -> i32 { -3 } } impl Iterator for It { type Item = i32; fn next(&mut self) -> Option<i32> { self.0 -= 1; if self.0 > 0 { Some(self.0) } else { None } } }
struct Col(Vec<i32>); impl Col { fn into_iter(&self) -> i32 { -4 } fn iter(&self) -> i32 { -5 } } impl IntoIterator for Col { type Item = i32; type IntoIter = std::vec::IntoIter<i32>; fn into_iter(self) -> Self::IntoIter { self.0.into_iter() } } impl<'a> IntoIterator for &'a Col { type Item = &'a i32; type IntoIter = std::slice::Iter<'a, i32>; fn into_iter(self) -> Self::IntoIter { self.0.iter() } } impl FromIterator<i32> for Col { fn from_iter<I: IntoIterator<Item = i32>>(i: I) -> Col { Col(i.into_iter().collect()) } } impl Col { fn from_iter(_: i32) -> i32 { -6 } }
struct W(String); impl W { fn write_str(&self) -> i32 { -7 } fn write(&self) -> i32 { -8 } fn flush(&self) -> i32 { -9 } fn read(&self) -> i32 { -10 } fn write_all(&self) -> i32 { -11 } } impl fmt::Write for W { fn write_str(&mut self, s: &str) -> fmt::Result { self.0.push_str(s); Ok(()) } }
struct IoW(Vec<u8>); impl IoW { fn write(&self) -> i32 { -8 } fn flush(&self) -> i32 { -9 } fn read(&self) -> i32 { -10 } } impl io::Write for IoW { fn write(&mut self, b: &[u8]) -> io::Result<usize> { self.0.extend(b); Ok(b.len()) } fn flush(&mut self) -> io::Result<()> { print!("flushed "); Ok(()) } } impl io::Read for IoW { fn read(&mut self, b: &mut [u8]) -> io::Result<usize> { let n = b.len().min(self.0.len()); b[..n].copy_from_slice(&self.0[..n]); self.0.drain(..n); Ok(n) } }
#[derive(Debug)] struct E; impl E { fn source(&self) -> i32 { -12 } fn description(&self) -> i32 { -13 } fn to_string(&self) -> i32 { -14 } } impl fmt::Display for E { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str("E") } } impl std::error::Error for E { fn source(&self) -> Option<&(dyn std::error::Error + 'static)> { None } }
fn main() {
    let mut n = N(5);
    println!("{} {} {} {} {} {} {}", n.fmt(), n.clone(), N::default(), n.eq(), n.hash(), n.cmp(), n.partial_cmp());
    println!("{} {} {} {} {} {} {} {} {} {} {} {}", n.drop(), n.deref(), n.deref_mut(), n.index(), n.add(), n.neg(), n.add_assign(), n.not(), N::from_str(""), n.borrow(), n.index_mut(), n.sum());
    let h = Holder { n: N(1), v: vec![N(2)], o: Some(Box::new(N(3))) }; let k = h.clone(); println!("{:?} {:?} {}", h, k, h == k); println!("{:?} {:?}", h.cmp(&k), Holder::default());
    println!("{} {}", *n, n.abs()); *n = 6; n[0] += 1; n += 10; println!("{} {} {} {}", n[0], &n + &n, -&n, !&n);
    println!("{:?} {:?}", "12".parse::<N>(), [N(1), N(2)].iter().sum::<N>());
    let mut m = HashMap::new(); m.insert(N(4), 1); println!("{:?} {:?}", m.get(&N(14)), m.contains_key(&N(5)));
    for i in It(3) { print!("{i} "); } println!("{} {} {} {:?}", It(3).next(), It(3).size_hint(), (&It(3)).into_iter(), It(4).collect::<Vec<_>>());
    let c: Col = (1..3).collect(); for i in &c { print!("{i} "); } println!("{} {} {}", c.iter(), Col::from_iter(1), (&c).into_iter()); for i in c { print!("{i} "); }
    let mut w = W(String::new()); write!(w, "{}-{}", 1, 2).unwrap(); println!("{} {} {}", w.0, w.write_str(), w.write_all() + w.write() + w.flush() + w.read());
    let mut o = IoW(vec![]); writeln!(o, "x{}", 1).unwrap(); o.write_all(b"yz").unwrap(); let mut s = String::new(); io::Write::flush(&mut o).unwrap(); println!("{} {} {}", o.write(), o.flush(), o.read()); o.read_to_string(&mut s).unwrap(); println!("{:?}", s);
    let b: Box<dyn std::error::Error> = Box::new(E); println!("{} {} {} {} {}", b, b.to_string(), E.to_string(), E.source(), E.description());
}
