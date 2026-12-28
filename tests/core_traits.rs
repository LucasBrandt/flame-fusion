use std::collections::*;
use std::collections::hash_map::DefaultHasher;
use std::hash::*;
use std::borrow::{Borrow, Cow};
use std::cmp::{Ordering, Reverse, max_by, min_by_key};
use std::convert::{Infallible, TryFrom, identity};
use std::ops::*;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
enum Lvl { #[default] Lo = 1, Mid = 5, Hi = 9 }
impl TryFrom<i32> for Lvl { type Error = String; fn try_from(x: i32) -> Result<Self, String> { Ok(match x { 1 => Lvl::Lo, 5 => Lvl::Mid, 9 => Lvl::Hi, _ => return Err(format!("no {x}")) }) } }
#[derive(Debug, Clone, PartialEq, PartialOrd, Default)]
struct P { a: f64, b: Option<String>, c: (u8, Vec<Lvl>) }
struct Ci(String);
impl PartialEq for Ci { fn eq(&self, o: &Ci) -> bool { self.0.eq_ignore_ascii_case(&o.0) } }
impl Eq for Ci {}
impl Hash for Ci { fn hash<H: Hasher>(&self, h: &mut H) { for b in self.0.bytes() { h.write_u8(b.to_ascii_lowercase()) } } }
fn h<T: Hash + ?Sized>(t: &T) -> u64 { let mut s = DefaultHasher::new(); t.hash(&mut s); s.finish() }
fn look<Q: ?Sized + Hash + Eq, V: Copy>(m: &HashMap<String, V>, q: &Q) -> Option<V> where String: Borrow<Q> { m.get(q).copied() }
fn abs(x: &mut Cow<[i32]>) { for i in 0..x.len() { if x[i] < 0 { x.to_mut()[i] = -x[i] } } }
struct Grid { w: usize, d: Vec<i32> }
impl Index<(usize, usize)> for Grid { type Output = i32; fn index(&self, (x, y): (usize, usize)) -> &i32 { &self.d[y * self.w + x] } }
impl IndexMut<(usize, usize)> for Grid { fn index_mut(&mut self, (x, y): (usize, usize)) -> &mut i32 { &mut self.d[y * self.w + x] } }
fn walk(n: i32) -> ControlFlow<String, i32> { if n > 2 { ControlFlow::Break(format!("at {n}"))? } ControlFlow::Continue(n + 1) }
fn opt(v: &[i32]) -> Option<i32> { let x = v.first()?; let y = v.get(1).filter(|y| **y > *x)?; Some(x + y) }
fn res(s: &str) -> Result<i32, Box<dyn std::error::Error>> { let n: i32 = s.trim().parse()?; if n < 0 { return Err("negative".into()) } Ok(u8::try_from(n)? as i32) }
fn main() {
    println!("{:?} {:?} {:?}", Lvl::try_from(5), Lvl::try_from(6), i32::try_from(300u32).and_then(u8::try_from));
    println!("{:?} {:?} {}", Lvl::Hi.max(Lvl::Lo), Lvl::default().cmp(&Lvl::Mid), Lvl::Mid as i32);
    let p = P { a: 1.0, b: Some("x".into()), c: (1, vec![Lvl::Lo]) };
    println!("{:?} {:?} {:?}", p.partial_cmp(&P { a: f64::NAN, ..p.clone() }), p < P { c: (1, vec![Lvl::Lo, Lvl::Lo]), ..p.clone() }, P::default());
    println!("{}", h("abc") == h(&"abc".to_string()) && h(&vec![1u8, 2]) == h(&[1u8, 2][..]) && h(&(1, 'a')) != h(&(1, 'b')) && h(&Some(3)) == h(&Some(3)) && h(&Box::new(4u16)) == h(&4u16));
    println!("{:x} {:x} {:x}", h(&1u64), h("rust"), h(&(1u8, "a", [2i32, 3], Lvl::Mid, Some(()), None::<i8>, true, 'z')));
    let mut m = HashMap::new(); m.insert(Ci("Abc".into()), 1); m.insert(Ci("aBC".into()), 2); println!("{} {:?}", m.len(), m.get(&Ci("ABC".into())));
    let mut n = HashMap::new(); n.insert("k".to_string(), 5); println!("{:?} {:?} {:?}", look(&n, "k"), look(&n, &"z".to_string()), n.get_key_value("k"));
    let v = [1, 2]; let mut c = Cow::Borrowed(&v[..]); abs(&mut c); println!("{}", matches!(c, Cow::Borrowed(_))); let w = [1, -2]; let mut c = Cow::from(&w[..]); abs(&mut c); println!("{} {:?} {:?}", matches!(c, Cow::Owned(_)), c, c.iter().sum::<i32>());
    let mut g = Grid { w: 2, d: vec![1, 2, 3, 4] }; g[(1, 1)] += 10; g[(0, 0)] = g[(1, 0)] * 2; std::mem::swap(&mut g[(0, 1)], &mut 77); println!("{:?}", g.d);
    println!("{:?} {:?} {:?}", walk(1), walk(3), walk(1).continue_value()); println!("{:?} {:?} {:?}", opt(&[1, 2]), opt(&[2, 1]), opt(&[]));
    for s in ["12", " 7 ", "x", "-1", "300"] { match res(s) { Ok(n) => print!("{n} "), Err(e) => print!("[{e}] ") } } println!();
    println!("{:?} {:?}", max_by(-3, 2, |a: &i32, b: &i32| a.abs().cmp(&b.abs())), min_by_key("aa", "b", |s| s.len())); println!("{:?}", [3, 1, 2].map(Reverse).iter().min());
    println!("{:?} {:?}", "b".cmp("a").reverse().then(Ordering::Less), 1.cmp(&1).then_with(|| 2.cmp(&1)).is_gt()); println!("{:?}", [1, 2].partial_cmp(&[1, 1]).map(Ordering::is_ge));
    println!("{:?}", (1, "a", 2.5) < (1, "b", 0.0)); println!("{:?} {:?}", Some(1) > None, Ok::<i32, i32>(9) < Err(0)); println!("{:?}", vec![Some(2), None, Some(1)].into_iter().max());
    println!("{:?}", [Some(1), Some(2)].into_iter().collect::<Option<BTreeSet<_>>>()); println!("{:?}", ["1", "x"].iter().map(|s| s.parse::<i32>().map_err(|e| e.to_string())).collect::<Result<Vec<_>, _>>());
    println!("{:?} {:?}", [Some(3), None].iter().flatten().sum::<i32>(), [Ok(2), Err("e")].into_iter().product::<Result<i32, _>>()); println!("{:?}", identity::<fn(i32) -> i32>(|x| x + 1)(2));
    let mut o = Some(3); if let Some(x) = o.as_mut() { *x += 1 } println!("{:?}", o.take()); println!("{:?}", o); println!("{:?}", o.get_or_insert(7)); println!("{:?}", o.map_or(0, |x| x * 2)); println!("{:?} {:?}", Some(4).xor(None::<i32>), Some((1, 'a')).unzip());
    println!("{:?} {:?}", Some(Ok::<i32, String>(1)).transpose(), Some(Some(1)).flatten()); println!("{:?} {:?}", Some("a").ok_or("none"), None::<i32>.ok_or_else(|| "lazy")); println!("{:?}", Some(5).is_some_and(|x| x > 4));
    let r: Result<u8, i32> = Err(-1); println!("{:?} {:?} {:?} {:?} {:?}", r.map_err(|e| e * 2), r.or_else(|e| if e < 0 { Ok::<u8, ()>(0) } else { Err(()) }), r.unwrap_or(3), r.ok(), r.as_ref().err()); println!("{:?}", r.iter().count() + r.into_iter().len());
    let f = |x: i32| -> Result<i32, Infallible> { Ok(x) }; let Ok(z) = f(4); println!("{z}"); println!("{:?}", u64::from(3u8) + u64::from(true) + u64::from('a' as u32)); println!("{:?}", <[i32; 3]>::default());
    println!("{:?}", (Bound::Included(1), Bound::<i32>::Unbounded).contains(&0)); println!("{:?} {:?}", (1..5).start_bound(), (..=3).end_bound()); println!("{:?}", BTreeMap::from([(1, 'a'), (5, 'b'), (9, 'c')]).range((Bound::Excluded(1), Bound::Included(9))).collect::<Vec<_>>());
}
