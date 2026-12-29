// Traits and types of the program's that are called like std's, which std's own code goes on using.
use std::collections::*; use std::ops::*; use std::rc::Rc; use std::cell::*; use std::sync::*; use std::fmt; use std::hash::{Hash, Hasher}; use std::io::{Read, Write};
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)] struct P { a: i32, b: String }
struct M(Vec<i32>);
impl Index<usize> for M { type Output = i32; fn index(&self, i: usize) -> &i32 { &self.0[i] } } impl IndexMut<usize> for M { fn index_mut(&mut self, i: usize) -> &mut i32 { &mut self.0[i] } }
impl Deref for M { type Target = Vec<i32>; fn deref(&self) -> &Vec<i32> { &self.0 } } impl DerefMut for M { fn deref_mut(&mut self) -> &mut Vec<i32> { &mut self.0 } }
impl Neg for M { type Output = M; fn neg(self) -> M { M(self.0.iter().map(|x| -x).collect()) } } impl Sub<i32> for M { type Output = M; fn sub(self, o: i32) -> M { M(self.0.iter().map(|x| x - o).collect()) } }
impl From<Vec<i32>> for M { fn from(v: Vec<i32>) -> M { M(v) } } impl std::iter::Sum for P { fn sum<I: Iterator<Item = P>>(it: I) -> P { it.fold(P::default(), |a, b| P { a: a.a + b.a, b: a.b + &b.b }) } }
impl FromIterator<i32> for M { fn from_iter<I: IntoIterator<Item = i32>>(i: I) -> M { M(i.into_iter().collect()) } } impl Extend<i32> for M { fn extend<I: IntoIterator<Item = i32>>(&mut self, i: I) { for x in i { self.0.push(x) } } }
impl std::str::FromStr for P { type Err = std::num::ParseIntError; fn from_str(s: &str) -> Result<P, Self::Err> { Ok(P { a: s.parse()?, b: s.into() }) } }
impl Drop for M { fn drop(&mut self) { print!("drop{} ", self.0.len()); } }
impl fmt::Display for P { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "<{}|{}>", self.a, self.b) } }
impl TryFrom<i64> for P { type Error = String; fn try_from(x: i64) -> Result<P, String> { if x > 0 { Ok(P { a: x as i32, b: x.to_string() }) } else { Err("no".into()) } } }
fn len<T: AsRef<[u8]>>(t: T) -> usize { t.as_ref().len() } fn show<S: Into<String>>(s: S) -> String { s.into() } fn sum<T: Copy + Sum2>(a: T) -> T { a.twice() } trait Sum2 { fn twice(self) -> Self; } impl<T: Add<Output = T> + Copy> Sum2 for T { fn twice(self) -> T { self + self } }
fn look<Q: ?Sized + Hash + Eq>(m: &HashMap<String, i32>, q: &Q) -> Option<i32> where String: std::borrow::Borrow<Q> { m.get(q).copied() }
struct D<R: Read> { inner: R } impl<R: Read> D<R> { fn go(&mut self) -> std::io::Result<usize> { let mut b = [0u8; 2]; let n = self.inner.read(&mut b[..])?; Ok(n) } }
mod q {
    pub trait AsRef<X> { fn as_ref(&self) -> X; }
    impl AsRef<u8> for u8 { fn as_ref(&self) -> u8 { 3 } }
    pub trait Into<X> { fn into(&self) -> X; }
    impl Into<u8> for u8 { fn into(&self) -> u8 { 4 } }
    pub trait Deref<X> { fn deref(&self) -> X; }
    impl Deref<u8> for u8 { fn deref(&self) -> u8 { 5 } }
    pub struct ScopedJoinHandle<X>(pub X);
    impl<X> ScopedJoinHandle<X> { pub fn zz(&self) -> u8 { 6 } }
}
fn odd() {
    use q::{AsRef, Deref, Into};
    println!("{} {} {} {}", AsRef::as_ref(&1u8), Into::into(&1u8), Deref::deref(&1u8), q::ScopedJoinHandle(1).zz());
}
fn main() {
    odd();
    let all: [(&[u8], u8); 1] = [(&b"abc"[..], 1)]; for (t, _) in all.iter() { let mut c = std::io::Cursor::new(t); let mut d = D { inner: &mut c }; println!("{:?}", d.go().unwrap()); }
    let mut bw = std::io::BufWriter::new(Vec::new()); bw.write_all(b"ab").unwrap(); println!("{:?}", bw.into_inner().unwrap()); let pb = std::path::PathBuf::from("a").join("b"); println!("{pb:?} {}", pb.display()); println!("{:?}", std::io::BufRead::lines(&b"x\ny"[..]).map(|l| l.unwrap()).collect::<Vec<_>>());
    let mut m: M = vec![3, 1, 2].into(); m[1] = 9; m.push(4); m.extend([7, 8]); let n = -M::from_iter(m.iter().copied()) - 1;
    println!("{} {:?} {}", m[1], n.0, m.len());
    let p: P = "12".parse().unwrap(); let q = P::try_from(5i64).unwrap(); println!("{p} {q:?} {:?} {}", P::try_from(-1i64), vec![p.clone(), q.clone()].into_iter().sum::<P>());
    println!("{} {} {} {}", len("abc"), len(vec![1u8]), show("x"), sum(4)); let mut h = HashMap::new(); h.insert("k".to_string(), 1); println!("{:?} {:?}", look(&h, "k"), h.entry("z".into()).or_insert(3));
    let c = Cell::new(1); c.set(c.get() + 1); let r = RefCell::new(vec![1]); r.borrow_mut().push(2); println!("{} {:?} {:?}", c.get(), r, Rc::new(5)); let mx = Arc::new(Mutex::new(0)); *mx.lock().unwrap() += 1; println!("{:?}", mx.lock().unwrap());
    let (tx, rx) = mpsc::channel(); std::thread::spawn(move || tx.send(3).unwrap()).join().unwrap(); println!("{:?}", rx.recv()); let mut o = Vec::new(); write!(o, "{}", 5).unwrap(); let mut b = [0u8; 1]; (&o[..]).read(&mut b).unwrap(); println!("{b:?}");
    let mut hs = std::hash::DefaultHasher::new(); p.hash(&mut hs); println!("{}", hs.finish() != 0); println!("{:?} {:?} {:?}", (1..4).cycle().take(5).collect::<VecDeque<_>>(), BTreeMap::from([(1, 2)]), p.cmp(&q)); println!("{:?}", std::time::Duration::from_millis(1500)); println!("{:?} {:?}", std::path::Path::new("/a/b").file_name(), (1..=3).rev().step_by(2).product::<i32>());
    let l = OnceLock::new(); l.set(4).unwrap(); println!("{:?} {:?}", l.get(), std::num::NonZero::new(5u8)); println!("{:?}", std::mem::size_of::<Option<Box<u8>>>());
}
