// An `Option<impl Iterator>` or an `impl Iterator<Item = impl Iterator>` can hold a range, which is no `Iter` in Ruby.
mod given {
    fn nest(n: u32) -> impl Iterator<Item = impl Iterator<Item = u32>> { (0..n).map(|x| 0..x) }
    fn opt(n: u32) -> Option<impl Iterator<Item = u32>> { (0..n).map(|x| x..5).last() }
    fn vs(n: u32) -> Vec<impl Iterator<Item = u32> + Clone> { (0..n).map(|x| x..5).collect() }
    fn fs(n: u32) -> impl Iterator<Item = impl Fn(u32) -> u32> { (0..n).map(|x| move |y| x + y) }
    fn ff(n: u32) -> impl Fn(u32) -> std::ops::Range<u32> { move |y| n..y }
    pub fn main() {
      for a in nest(3) { println!("{}", a.map(|x| x.pow(2)).sum::<u32>()); }
      println!("{:?}", opt(3).unwrap().map(|x| x + 1).collect::<Vec<_>>());
      for a in vs(3) { println!("{} {}", a.clone().count(), a.map(|x| x + 1).sum::<u32>()); }
      for f in fs(3) { println!("{}", f(2)); } println!("{}", ff(1)(5).map(|x| x + 1).sum::<u32>());
    }
}

mod called_again {
    use std::collections::HashMap;
    fn a(n: u32) -> Option<impl Iterator<Item = u32>> { if n == 0 { return None; } if let Some(it) = a(n - 1) { let v: Vec<_> = it.map(|x| x * 2).collect(); println!("{:?}", v); } Some(n..n + 3) }
    fn b(n: u32) -> (impl Iterator<Item = u32>, impl DoubleEndedIterator<Item = String> + Clone) { if n > 0 { let (x, y) = b(n - 1); for i in x { print!("{} ", i); } println!("{:?} {:?}", y.clone().rev().next(), y.zip(1..).collect::<Vec<_>>()); } (0..n, (0..n).map(|x| x.to_string())) }
    fn total(it: impl Iterator<Item = u32>) -> u32 { it.sum() }
    fn c(n: u32) -> Box<impl Iterator<Item = u32>> { if n > 0 { println!("{}", total(c(n - 1))); let mut i = c(n - 1); println!("{:?} {:?} {}", i.next(), i.by_ref().next(), i.count()); } Box::new((0..n).filter(|x| x % 2 == 0)) }
    struct My(u32); impl Iterator for My { type Item = u32; fn next(&mut self) -> Option<u32> { if self.0 == 0 { None } else { self.0 -= 1; Some(self.0) } } }
    impl My { fn sum(&self) -> u32 { 77 } }
    fn d(n: u32) -> Vec<impl Iterator<Item = u32>> { if n > 0 { for i in d(n - 1) { println!("{}", i.sum::<u32>()); } } vec![My(n), My(n + 1)] }
    trait Src { fn all(&self) -> Option<impl Iterator<Item = u32>>; fn each(&self) -> impl Iterator<Item = impl Iterator<Item = u32>>; }
    impl Src for u32 { fn all(&self) -> Option<impl Iterator<Item = u32>> { Some(0..*self) } fn each(&self) -> impl Iterator<Item = impl Iterator<Item = u32>> { (0..*self).map(|x| 0..x) } }
    fn e<S: Src>(s: S) -> u32 { s.all().unwrap().sum::<u32>() + s.each().map(|x| x.count() as u32).sum::<u32>() }
    fn f<'a>(v: &'a [u32], n: usize) -> Result<impl Iterator<Item = &'a u32> + 'a, String> { if n > v.len() { return Err("no".into()); } Ok(v[..n].iter()) }
    fn g(flag: bool) -> Option<impl IntoIterator<Item = char>> { if flag { Some(['a', 'b']) } else { None } }
    fn h() -> HashMap<u32, impl Iterator<Item = u32>> { (0..1).map(|x| (x, x..4)).collect() }
    pub fn main() { println!("{}", a(3).unwrap().count()); let (x, y) = b(2); println!("{} {}", x.count(), y.count()); c(4); for i in d(2) { println!("{}", i.count()); } println!("{}", e(4u32)); println!("{:?} {:?}", f(&[1, 2, 3], 2).unwrap().collect::<Vec<_>>(), f(&[1], 2).err()); for c in g(true).into_iter().flatten() { println!("{}", c); } for (k, v) in h() { println!("{} {}", k, v.sum::<u32>()); } }
}

mod more {
    fn into(n: u32) -> impl IntoIterator<Item = u32> + Clone { if n > 0 { let l = into(n - 1); for x in l.clone() { print!("{} ", x + 1); } println!("{}", l.into_iter().count()); } vec![n; n as usize] }
    fn de(n: u32) -> impl DoubleEndedIterator<Item = String> + ExactSizeIterator { if n > 0 { println!("{} {:?}", de(n - 1).len(), de(n - 1).rev().map(|x| x.len()).collect::<Vec<_>>()); } (0..n).map(|x| x.to_string()) }
    fn nest(n: u32) -> impl Iterator<Item = impl Iterator<Item = u32>> { if n > 0 { for a in nest(n - 1) { println!("{}", a.map(|x| x.pow(2)).sum::<u32>()); } } (0..n).map(|x| 0..x) }
    fn cl(n: u32) -> impl Fn(u32) -> Box<dyn Fn(u32) -> u32> { if n > 0 { println!("{}", cl(n - 1)(2)(3)); } move |a| Box::new(move |b| a * b + n) }
    fn mk(n: u32) -> impl FnMut() -> u32 { let mut inner = if n > 0 { mk(n - 1)() } else { 0 }; move || { inner += 1; inner } }
    fn tr(n: u32, items: &mut Vec<u32>) -> Box<dyn Iterator<Item = u32>> { items.push(n); if n == 0 { Box::new(std::iter::empty()) } else { Box::new(tr(n - 1, items).chain(std::iter::once(n))) } }
    pub fn main() { println!("{}", into(3).into_iter().sum::<u32>()); println!("{}", de(3).len()); println!("{}", nest(4).count()); println!("{}", cl(2)(3)(4)); let mut m = mk(3); println!("{} {}", m(), m()); let mut v = vec![]; println!("{:?} {:?}", tr(3, &mut v).collect::<Vec<_>>(), v); }
}

fn main() {
    given::main();
    called_again::main();
    more::main();
}
