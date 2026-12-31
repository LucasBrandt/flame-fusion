// Iterators with a `fold` of their own that are enums, references, pairs, or behind a trait.
use std::collections::*;
enum E { A(u32), B { n: u32 } }
impl Iterator for E {
    type Item = u32;
    fn next(&mut self) -> Option<u32> { print!("n"); match self { E::A(n) | E::B { n } => if *n == 0 { None } else { *n -= 1; Some(*n) } } }
    fn fold<B, F: FnMut(B, u32) -> B>(self, init: B, mut f: F) -> B { print!("F"); let mut a = init; let (E::A(n) | E::B { n }) = self; for i in 0..n { a = f(a, i + 10); } a }
    fn count(self) -> usize { print!("C"); match self { E::A(_) => 1, E::B { .. } => 2 } }
}
struct T { n: u32 }
impl Iterator for &mut T {
    type Item = u32;
    fn next(&mut self) -> Option<u32> { print!("n"); if self.n == 0 { None } else { self.n -= 1; Some(self.n) } }
    fn fold<B, F: FnMut(B, u32) -> B>(self, init: B, mut f: F) -> B { print!("F"); let mut a = init; while self.n > 0 { self.n -= 1; a = f(a, self.n + 20); } a }
}
struct R<'a> { l: &'a [String] }
impl<'a> Iterator for R<'a> {
    type Item = &'a String;
    fn next(&mut self) -> Option<&'a String> { print!("n"); let (a, b) = self.l.split_first()?; self.l = b; Some(a) }
    fn fold<B, F: FnMut(B, &'a String) -> B>(self, init: B, mut f: F) -> B { print!("F"); let mut a = init; for x in self.l.iter().rev() { a = f(a, x); } a }
}
struct P(u32);
impl Iterator for P {
    type Item = (String, u32);
    fn next(&mut self) -> Option<(String, u32)> { print!("n"); if self.0 == 0 { None } else { self.0 -= 1; Some((format!("k{}", self.0), self.0)) } }
    fn for_each<F: FnMut((String, u32))>(self, mut f: F) { print!("E"); for i in 0..self.0 { f((format!("e{i}"), i)); } }
}
struct V { v: Vec<u32> }
impl IntoIterator for V { type Item = u32; type IntoIter = E; fn into_iter(self) -> E { E::A(self.v.len() as u32) } }
trait Shape { fn sizes(&self) -> Box<dyn Iterator<Item = u32> + '_>; fn it(&self) -> E; }
struct S; impl Shape for S { fn sizes(&self) -> Box<dyn Iterator<Item = u32> + '_> { Box::new(E::A(3)) } fn it(&self) -> E { E::B { n: 2 } } }
struct Holder<I: Iterator<Item = u32>> { i: std::iter::Peekable<I> }
impl<I: Iterator<Item = u32>> Holder<I> { fn total(self) -> u32 { self.i.sum() } fn some(&mut self) -> u32 { self.i.by_ref().take(1).sum() } }
fn main() {
    println!("{} {}", E::A(3).sum::<u32>(), E::B { n: 3 }.count());
    println!("{:?}", E::A(3).chain(E::B { n: 2 }).max());
    let mut t = T { n: 3 };
    println!("{}", (&mut t).sum::<u32>());
    let mut t = T { n: 3 };
    println!("{:?} {}", (&mut t).map(|x| x + 1).max(), t.n);
    let l = vec!["a".to_string(), "b".to_string()];
    println!("{}", R { l: &l }.cloned().collect::<String>());
    println!("{:?}", R { l: &l }.map(|s| s.as_str()).collect::<Vec<_>>());
    println!("{:?}", R { l: &l }.fold(0, |a, s| a + s.len()));
    println!("{:?}", R { l: &l }.map(|s| s.len()).sum::<usize>());
    println!("{:?}", R { l: &l }.copied_len());
    println!("{:?}", P(2).collect::<HashMap<_, _>>().contains_key("e0"));
    println!("{:?}", P(2).collect::<BTreeMap<_, _>>());
    let mut m = HashMap::new(); m.extend(P(2)); println!("{:?}", m.contains_key("e1"));
    let mut m = BTreeMap::new(); m.extend(P(2)); println!("{:?}", m);
    println!("{}", V { v: vec![1, 2] }.into_iter().sum::<u32>());
    let mut v = VecDeque::from([1]); v.extend(V { v: vec![1, 2] }); println!("{:?}", v);
    println!("{} {}", S.sizes().sum::<u32>(), S.it().sum::<u32>());
    let d: &dyn Shape = &S; println!("{}", d.it().count());
    let mut h = Holder { i: E::A(4).peekable() }; println!("{} {}", h.some(), h.total());
    let mut s = String::new(); s.extend(E::A(3).map(|x| char::from(b'a' + x as u8 % 7))); println!("{s}");
    println!("{}", std::iter::once(5).chain(E::A(2)).map(|x| x.to_string()).collect::<Vec<_>>().join(","));
    println!("{}", E::A(2).map(|x| x as f64).sum::<f64>());
    println!("{:?}", E::A(2).map(|x| if x > 10 { Err(x) } else { Ok(x) }).collect::<Result<Vec<_>, _>>());
    println!("{:?}", E::A(2).fuse().inspect(|x| print!("[{x}]")).last());
    let h = std::thread::spawn(|| E::A(2).sum::<u32>()); println!("{}", h.join().unwrap());
    println!("{:?}", E::A(4).scan(0, |a, x| { *a += x; Some(*a) }).sum::<u32>());
    println!("{:?}", E::A(4).map_while(|x| x.checked_sub(1)).sum::<u32>());
    println!("{:?}", E::A(4).cycle_(3));
    println!("{:?}", (E::A(2), E::A(1)).0.zip(E::A(9)).count());
    println!("{:?}", [E::A(2), E::A(1)].into_iter().map(|e| e.sum::<u32>()).collect::<Vec<_>>());
    println!("{:?}", Some(E::A(2)).into_iter().flatten().sum::<u32>());
    println!("{:?}", [E::A(2), E::A(1)].iter_mut().map(|e| e.next()).collect::<Vec<_>>());
    println!("{:?}", [E::A(2), E::A(1)].iter_mut().flatten().sum::<u32>());
    println!("{:?}", [E::A(2), E::A(1)].iter_mut().map(|e| e.sum::<u32>()).collect::<Vec<_>>());
}
trait X { fn copied_len(self) -> usize; }
impl<'a> X for R<'a> { fn copied_len(self) -> usize { self.map(|x| x.len()).count() } }
trait Y: Iterator + Sized { fn cycle_(self, n: usize) -> usize { self.take(n).count() } }
impl Y for E {}
