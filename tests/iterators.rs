use std::collections::*;
use std::iter::{self, FusedIterator, Peekable};
struct Log { n: u32, back: u32 }
impl Iterator for Log {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        print!("n{} ", self.n);
        if self.n < self.back { self.n += 1; Some(self.n - 1) } else { None }
    }
    fn size_hint(&self) -> (usize, Option<usize>) { let k = (self.back - self.n) as usize; (k / 2, Some(k)) }
    fn nth(&mut self, k: usize) -> Option<u32> { print!("nth({}) ", k); self.n = (self.n + k as u32).min(self.back); self.next() }
}
impl DoubleEndedIterator for Log {
    fn next_back(&mut self) -> Option<u32> {
        print!("b{} ", self.back);
        if self.n < self.back { self.back -= 1; Some(self.back) } else { None }
    }
}
fn log(n: u32) -> Log { Log { n: 0, back: n } }
fn show<I: Iterator>(name: &str, it: I) where I::Item: std::fmt::Debug {
    print!("{name}: {:?} ", it.size_hint());
    let v: Vec<_> = it.collect();
    println!("=> {:?}", v);
}
fn sum_all<T: IntoIterator>(t: T) -> i64 where T::Item: Into<i64> { t.into_iter().map(Into::into).sum() }
struct Tokens<'a> { chars: Peekable<std::str::Chars<'a>> }
impl<'a> Iterator for Tokens<'a> {
    type Item = String;
    fn next(&mut self) -> Option<String> {
        while self.chars.next_if(|c| c.is_whitespace()).is_some() {}
        let c = *self.chars.peek()?;
        let mut s = String::new();
        if c.is_ascii_digit() {
            while let Some(d) = self.chars.next_if(|c| c.is_ascii_digit()) { s.push(d); }
        } else { s.push(self.chars.next().unwrap()); }
        Some(s)
    }
}
impl FusedIterator for Tokens<'_> {}
struct Evens<I: Iterator<Item = u32>> { inner: Peekable<I>, seen: usize }
impl<I: Iterator<Item = u32>> Iterator for Evens<I> {
    type Item = (u32, bool);
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let x = self.inner.next()?;
            self.seen += 1;
            if x % 2 == 0 { return Some((x, self.inner.peek().is_none())); }
        }
    }
}
fn boxed<'a>(k: u8, v: &'a [i32]) -> Box<dyn Iterator<Item = i32> + 'a> {
    match k { 0 => Box::new(v.iter().copied()), 1 => Box::new(v.iter().rev().map(|x| x * 10)), 2 => Box::new(iter::empty()), _ => Box::new(iter::repeat(k as i32).take(2)) }
}
fn main() {
    show("log", log(4));
    show("skip", log(6).skip(2));
    show("step", log(7).step_by(3));
    show("take", log(6).take(2));
    show("skiptake", log(9).skip(1).take(3));
    show("rev", log(3).rev());
    show("chain", log(2).chain(log(1)));
    show("zip", log(2).zip(log(4)));
    show("zip2", log(4).zip(log(2)));
    show("peek", { let mut p = log(3).peekable(); p.peek(); p });
    show("fuse", log(1).fuse());
    show("filter", log(5).filter(|x| x % 2 == 1));
    show("tw", log(5).take_while(|x| *x < 2));
    show("sw", log(5).skip_while(|x| *x < 3));
    show("mw", log(5).map_while(|x| if x < 2 { Some(x * 2) } else { None }));
    show("scan", log(5).scan(1, |s, x| { *s += x; if *s > 5 { None } else { Some(*s) } }));
    show("flat", log(3).flat_map(|x| 0..x));
    show("insp", log(2).inspect(|x| print!("i{x} ")));
    show("en", log(3).enumerate().skip(1));
    let mut it = log(10);
    println!("{:?}", it.nth(2)); println!("{:?}", it.by_ref().take(2).collect::<Vec<_>>());
    println!("{:?} {:?}", it.next(), it.next_back());
    println!("{:?}", it.map(|x| { print!("m{x} "); x }).nth(1));
    // zip side effects
    let a = [1, 2, 3, 4]; let b = [10, 20];
    let z: Vec<_> = a.iter().map(|x| { print!("a{x} "); x }).zip(b.iter()).collect(); println!("{z:?}");
    for p in a.iter().map(|x| { print!("a{x} "); x }).zip(b.iter()) { print!("{p:?} "); } println!();
    a.iter().map(|x| { print!("a{x} "); x }).zip(b.iter()).for_each(|p| print!("{p:?} ")); println!();
    println!("{:?}", a.iter().map(|x| { print!("a{x} "); x }).zip(b.iter()).rev().collect::<Vec<_>>());
    println!("{:?}", b.iter().zip(a.iter().map(|x| { print!("a{x} "); x })).next_back());
    // cycle
    println!("{:?}", a.iter().take(2).map(|x| { print!("c{x} "); x }).cycle().take(5).collect::<Vec<_>>());
    println!("{:?}", a.iter().cycle().skip(3).step_by(2).take(4).collect::<Vec<_>>());
    println!("{:?} {:?}", a.iter().cycle().size_hint(), (0..0).cycle().size_hint());
    // double ended
    let mut d = (0..10).step_by(3); println!("{:?} {:?} {:?} {:?} {:?}", d.next_back(), d.next(), d.len(), d.next_back(), d.next());
    let mut d = a.iter().chain(&b).enumerate().filter(|(i, _)| i % 2 == 0).map(|(i, x)| i as i32 * x);
    println!("{:?}", d.next());
    let mut e = a.iter().enumerate(); println!("{:?} {:?} {:?} {:?}", e.next_back(), e.nth(1), e.next(), e.next());
    let mut t = a.iter().skip(1).take(2); println!("{:?} {:?} {:?} {:?}", t.len(), t.next_back(), t.next_back(), t.next_back());
    let mut f = [[1, 2], [3, 4], [5, 6]].into_iter().flatten(); println!("{:?} {:?} {:?} {:?}", f.next(), f.next_back(), f.next_back(), f.size_hint());
    let mut f = vec![vec![1, 2], vec![], vec![5, 6]].into_iter().flatten(); println!("{:?} {:?} {:?} {:?}", f.next(), f.next_back(), f.size_hint(), f.next_back());
    // peekable
    let mut p = "12+ 345".chars().peekable();
    let n: String = iter::from_fn(|| p.next_if(|c| c.is_ascii_digit())).collect(); println!("{n} {:?}", p.next_if_eq(&'+'));
    if let Some(c) = p.peek_mut() { *c = 'Z'; } println!("{:?}", p.collect::<String>());
    let t = Tokens { chars: "12 +(3 4)".chars().peekable() }; println!("{:?}", t.collect::<Vec<_>>());
    let mut e = Evens { inner: log(6).peekable(), seen: 0 }; println!("{:?} seen {}", e.by_ref().collect::<Vec<_>>(), e.seen);
    for k in 0..4 { println!("{:?}", boxed(k, &a).collect::<Vec<_>>()); }
    let mut many: Vec<Box<dyn Iterator<Item = i32>>> = vec![Box::new(0..3), Box::new(vec![7, 8].into_iter()), Box::new(iter::once(9))];
    let mut out = vec![];
    while !many.is_empty() { many.retain_mut(|i| match i.next() { Some(x) => { out.push(x); true } None => false }); }
    println!("{out:?}");
    println!("{} {}", sum_all(vec![1i32, 2]), sum_all([3u8, 4]));
    // clone
    let c = "héllo".chars(); let mut c2 = c.clone(); c2.next(); println!("{:?} {} {:?} {:?}", c.size_hint(), c2.as_str(), c2.size_hint(), c.rev().collect::<String>());
    // compare
    println!("{} {} {:?} {}", a.iter().eq([1, 2, 3, 4].iter()), a.iter().lt(b.iter()), [1.0, f64::NAN].iter().partial_cmp([1.0, 2.0].iter()), log(3).eq(log(5)));
    println!("{:?} {:?}", ["bb", "a", "cc"].iter().max_by_key(|s| s.len()), ["bb", "a", "cc"].iter().min_by_key(|s| s.len()));
    println!("{:?}", [3, 1, 2].iter().max_by(|a, b| { print!("{a}?{b} "); a.cmp(b) }));
    println!("{:?}", [3, 1, 2].iter().min_by(|a, b| { print!("{a}?{b} "); a.cmp(b) }));
    let (x, y): (Vec<i32>, HashSet<char>) = vec![(1, 'a'), (2, 'a')].into_iter().unzip(); println!("{x:?} {y:?}");
    let (x, y): (BTreeSet<i32>, BTreeSet<i32>) = [3, 1, 2, 1].into_iter().partition(|x| x % 2 == 1); println!("{x:?} {y:?}");
    println!("{:?}", ["1", "x", "3"].iter().map(|s| { print!("p{s} "); s.parse::<i32>() }).collect::<Result<Vec<_>, _>>().is_err());
    println!("{:?}", [Some(1), None, Some(2)].into_iter().sum::<Option<i32>>());
    println!("{:?} {:?}", (1..=4).try_fold(0i8, |a, x| a.checked_add(x * 30)), (1..=4).product::<i32>());
    println!("{:?}", iter::successors(Some(1u32), |x| { print!("s{x} "); x.checked_mul(10) }).take(3).collect::<Vec<_>>());
    let e: [f64; 0] = []; println!("{:?} {:?}", e.iter().sum::<f64>(), [1.5f32, 2.0].iter().sum::<f32>());
    println!("{:?}", ('a'..='e').rev().step_by(2).collect::<String>()); println!("{:?}", ('x'..'{').chain('Z'..='a').collect::<String>());
    println!("{:?} {:?}", (0..).size_hint(), iter::repeat(1).map(|x| x + 1).size_hint());
    println!("{:?}", [1, 2, 4, 4].iter().is_sorted_by(|a, b| a < b)); println!("{:?}", a.iter().rposition(|x| { print!("r{x} "); *x == 2 }));
    println!("{:?}", a.iter().rev().skip_while(|x| **x > 2).collect::<VecDeque<_>>()); println!("{:?}", a.iter().map(|x| x + 1).rev().last());
    println!("{:?} {:?}", a.iter().copied().reduce(|x, y| x * y), a.iter().rfold(String::new(), |s, x| s + &x.to_string()));
    let mut r = 0..5; r.nth(1); r.next_back(); println!("{:?} {:?}", r, r.len()); let mut q = 1..=3; q.next(); println!("{:?} {:?}", q, q.contains(&1));
}
