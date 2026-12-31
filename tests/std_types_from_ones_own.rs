// Std's traits for std's types, with a type of the program's as the argument: Extend, FromIterator, operators, Index, From ..
use std::ops::*; use std::iter::*; use std::borrow::Borrow; use std::collections::*; use std::cmp::Ordering;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] struct M(i32);
static ONE: M = M(1);
impl Extend<M> for Vec<u8> { fn extend<I: IntoIterator<Item = M>>(&mut self, i: I) { for m in i { self.push(m.0 as u8 + 100) } } }
impl Extend<M> for String { fn extend<I: IntoIterator<Item = M>>(&mut self, i: I) { for m in i { self.push_str(&format!("<{}>", m.0)) } } }
impl FromIterator<M> for Vec<u8> { fn from_iter<I: IntoIterator<Item = M>>(i: I) -> Self { i.into_iter().map(|m| m.0 as u8 + 50).collect() } }
impl FromIterator<M> for String { fn from_iter<I: IntoIterator<Item = M>>(i: I) -> Self { i.into_iter().map(|m| format!("[{}]", m.0)).collect() } }
impl<'a> FromIterator<&'a M> for String { fn from_iter<I: IntoIterator<Item = &'a M>>(i: I) -> Self { i.into_iter().map(|m| format!("&{}", m.0)).collect() } }
impl PartialEq<M> for i32 { fn eq(&self, o: &M) -> bool { *self == -o.0 } } impl PartialOrd<M> for i32 { fn partial_cmp(&self, o: &M) -> Option<Ordering> { o.0.partial_cmp(self) } }
impl Add<M> for i32 { type Output = String; fn add(self, o: M) -> String { format!("{self}+{}", o.0) } } impl AddAssign<M> for i32 { fn add_assign(&mut self, o: M) { *self = *self * 10 + o.0 } } impl Mul<&M> for f64 { type Output = M; fn mul(self, o: &M) -> M { M((self * o.0 as f64) as i32) } }
impl AddAssign<M> for String { fn add_assign(&mut self, o: M) { *self = format!("{}{self}", o.0) } } impl Add<M> for String { type Output = i32; fn add(self, o: M) -> i32 { self.len() as i32 + o.0 } }
impl Index<M> for Vec<i32> { type Output = i32; fn index(&self, m: M) -> &i32 { &self[self.len() - m.0 as usize] } } impl IndexMut<M> for Vec<i32> { fn index_mut(&mut self, m: M) -> &mut i32 { let n = self.len(); &mut self[n - m.0 as usize] } } impl Index<M> for str { type Output = str; fn index(&self, m: M) -> &str { &self[m.0 as usize..] } }
impl AsRef<M> for str { fn as_ref(&self) -> &M { &ONE } } impl Borrow<M> for String { fn borrow(&self) -> &M { &ONE } }
impl From<M> for Vec<u8> { fn from(m: M) -> Self { vec![m.0 as u8; 2] } } impl From<M> for String { fn from(m: M) -> Self { format!("M{}", m.0) } } impl TryFrom<M> for u8 { type Error = String; fn try_from(m: M) -> Result<u8, String> { if m.0 < 5 { Ok(m.0 as u8) } else { Err(m.into()) } } }
impl Not for M { type Output = i32; fn not(self) -> i32 { !self.0 } } impl RangeBounds<M> for M { fn start_bound(&self) -> Bound<&M> { Bound::Unbounded } fn end_bound(&self) -> Bound<&M> { Bound::Unbounded } }
fn total<S: Sum<M>>() -> S { [M(1), M(2)].into_iter().sum() } impl Sum<M> for i64 { fn sum<I: Iterator<Item = M>>(i: I) -> i64 { -i.map(|m| m.0 as i64).fold(0, |a, b| a + b) } } impl Product<M> for f32 { fn product<I: Iterator<Item = M>>(i: I) -> f32 { i.count() as f32 } }
fn gather<C: FromIterator<M> + Extend<M>>() -> C { let mut c: C = [M(1), M(2)].into_iter().collect(); c.extend([M(3)]); c }
fn plus<A: Add<M>>(a: A) -> A::Output { a + M(9) }
fn main() {
    let two = || [M(1), M(2)].into_iter();
    let mut v = vec![1u8]; v.extend(two()); v.extend([7u8, 8]); v.extend(&[9u8]); println!("{v:?}");
    let mut s = String::from("s"); s.extend(two()); s.extend(['x']); s.extend(["yy"]); println!("{s}");
    let a: Vec<u8> = two().collect(); let b = two().collect::<String>(); let c: String = [M(1)].iter().collect(); let d = String::from_iter(two()); let e = Vec::<u8>::from_iter(two()); println!("{a:?} {b} {c} {d} {e:?}");
    println!("{} {} {} {}", 1 == M(-1), 1 == M(1), 1 < M(5), 1 != M(1)); let mut n = 4; n += M(2); println!("{} {n} {:?}", 3 + M(4), 2.5 * &M(4));
    let mut s = String::from("s"); s += M(3); s += "k"; println!("{s} {}", s.clone() + M(10));
    let mut v = vec![1, 2, 3]; v[M(1)] += 5; println!("{} {} {v:?} {}", v[M(1)], v[0], &"hello"[M(2)]);
    let r: &M = "x".as_ref(); let st = String::new(); let q: &M = st.borrow(); let t: &str = "x".as_ref(); println!("{r:?} {q:?} {t}");
    println!("{:?} {} {:?} {:?}", Vec::from(M(3)), String::from(M(4)), u8::try_from(M(3)), u8::try_from(M(7))); let i: String = M(5).into(); let j: Result<u8, _> = M(6).try_into(); println!("{i} {j:?}");
    println!("{} {} {}", total::<i64>(), two().product::<f32>(), !M(5)); println!("{:?} {}", gather::<Vec<u8>>(), gather::<String>()); println!("{} {}", plus(1), plus(String::from("abc")));
    let o: Option<String> = [Some(M(1)), Some(M(2))].into_iter().collect(); let r: Result<Vec<u8>, ()> = [Ok(M(1)), Ok(M(2))].into_iter().collect(); println!("{o:?} {r:?}");
    let (x, y): (String, Vec<u8>) = [(M(1), M(2)), (M(3), M(4))].into_iter().unzip(); println!("{x} {y:?}");
}
