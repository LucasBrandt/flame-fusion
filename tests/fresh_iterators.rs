// exit: 101
//! Iterator adaptors in the style of a utility crate, used through an extension trait.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt::{Debug, Display, Write};
use std::hash::Hash;
use std::iter::{self, FusedIterator, Peekable};
use std::cell::RefCell;
use std::ops::ControlFlow;

pub trait IterExt: Iterator {
    fn chunked(self, n: usize) -> Chunked<Self>
    where
        Self: Sized,
    {
        assert_ne!(n, 0);
        Chunked { inner: self, n }
    }

    fn windowed<const N: usize>(self) -> Windowed<Self, N>
    where
        Self: Sized,
        Self::Item: Clone,
    {
        Windowed { inner: self, buf: VecDeque::with_capacity(N) }
    }

    fn dedup_by_key<K: PartialEq, F: FnMut(&Self::Item) -> K>(self, f: F) -> DedupBy<Self, F, K>
    where
        Self: Sized,
    {
        DedupBy { inner: self, f, last: None }
    }

    fn unique(self) -> impl Iterator<Item = Self::Item>
    where
        Self: Sized,
        Self::Item: Hash + Eq + Clone,
    {
        let mut seen = HashSet::new();
        self.filter(move |x| seen.insert(x.clone()))
    }

    fn merge_by<J, F>(self, other: J, f: F) -> Merge<Self, J::IntoIter, F>
    where
        Self: Sized,
        J: IntoIterator<Item = Self::Item>,
        F: FnMut(&Self::Item, &Self::Item) -> bool,
    {
        Merge { a: self.peekable(), b: other.into_iter().peekable(), first: f }
    }

    fn group_adjacent<K: PartialEq>(self, mut key: impl FnMut(&Self::Item) -> K) -> impl Iterator<Item = (K, Vec<Self::Item>)>
    where
        Self: Sized,
    {
        let mut inner = self.peekable();
        iter::from_fn(move || {
            let first = inner.next()?;
            let k = key(&first);
            let mut group = vec![first];
            while let Some(x) = inner.next_if(|x| key(x) == k) {
                group.push(x);
            }
            Some((k, group))
        })
    }

    fn intersperse_with_fn(self, mut sep: impl FnMut() -> Self::Item) -> impl Iterator<Item = Self::Item>
    where
        Self: Sized,
    {
        let mut inner = self.peekable();
        let mut pending = false;
        iter::from_fn(move || {
            if pending && inner.peek().is_some() {
                pending = false;
                Some(sep())
            } else {
                pending = true;
                inner.next()
            }
        })
    }

    fn joined(&mut self, sep: &str) -> String
    where
        Self::Item: Display,
    {
        let Some(first) = self.next() else { return String::new() };
        let mut s = first.to_string();
        self.for_each(|x| write!(s, "{sep}{x}").unwrap());
        s
    }

    fn counts(self) -> HashMap<Self::Item, usize>
    where
        Self: Sized,
        Self::Item: Eq + Hash,
    {
        let mut m = HashMap::new();
        self.for_each(|x| *m.entry(x).or_default() += 1);
        m
    }

    fn minmax(self) -> Option<(Self::Item, Self::Item)>
    where
        Self: Sized,
        Self::Item: PartialOrd + Copy,
    {
        self.fold(None, |acc, x| match acc {
            None => Some((x, x)),
            Some((lo, hi)) => Some((if x < lo { x } else { lo }, if x > hi { x } else { hi })),
        })
    }

    fn exactly_one(mut self) -> Result<Self::Item, Option<(Self::Item, Self::Item)>>
    where
        Self: Sized,
    {
        match (self.next(), self.next()) {
            (Some(x), None) => Ok(x),
            (Some(a), Some(b)) => Err(Some((a, b))),
            (None, _) => Err(None),
        }
    }

    fn fold_while<B>(&mut self, init: B, mut f: impl FnMut(B, Self::Item) -> ControlFlow<B, B>) -> B
    where
        Self: Sized,
    {
        match self.try_fold(init, |b, x| f(b, x)) {
            ControlFlow::Continue(b) | ControlFlow::Break(b) => b,
        }
    }

    fn cartesian<J>(self, other: J) -> impl Iterator<Item = (Self::Item, J::Item)>
    where
        Self: Sized,
        Self::Item: Clone,
        J: IntoIterator + Clone,
    {
        self.flat_map(move |a| iter::repeat(a).zip(other.clone()))
    }

    fn tee_into(self, log: &RefCell<Vec<Self::Item>>) -> impl Iterator<Item = Self::Item>
    where
        Self: Sized,
        Self::Item: Clone,
    {
        self.inspect(move |x| log.borrow_mut().push(x.clone()))
    }
}

impl<I: Iterator + ?Sized> IterExt for I {}

pub struct Chunked<I> {
    inner: I,
    n: usize,
}
impl<I: Iterator> Iterator for Chunked<I> {
    type Item = Vec<I::Item>;
    fn next(&mut self) -> Option<Self::Item> {
        let v: Vec<_> = self.inner.by_ref().take(self.n).collect();
        (!v.is_empty()).then_some(v)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let (lo, hi) = self.inner.size_hint();
        (lo.div_ceil(self.n), hi.map(|h| h.div_ceil(self.n)))
    }
}
impl<I: ExactSizeIterator> ExactSizeIterator for Chunked<I> {}

#[derive(Clone)]
pub struct Windowed<I: Iterator, const N: usize> {
    inner: I,
    buf: VecDeque<I::Item>,
}
impl<I: Iterator<Item: Clone>, const N: usize> Iterator for Windowed<I, N> {
    type Item = [I::Item; N];
    fn next(&mut self) -> Option<[I::Item; N]> {
        if self.buf.len() == N {
            self.buf.pop_front();
        }
        while self.buf.len() < N {
            self.buf.push_back(self.inner.next()?);
        }
        let v: Vec<_> = self.buf.iter().cloned().collect();
        v.try_into().ok()
    }
}

pub struct DedupBy<I, F, K> {
    inner: I,
    f: F,
    last: Option<K>,
}
impl<I: Iterator, K: PartialEq, F: FnMut(&I::Item) -> K> Iterator for DedupBy<I, F, K> {
    type Item = I::Item;
    fn next(&mut self) -> Option<I::Item> {
        let Self { inner, f, last } = self;
        inner.find(|x| {
            let k = f(x);
            last.replace(k) != *last
        })
    }
}

pub struct Merge<A: Iterator, B: Iterator, F> {
    a: Peekable<A>,
    b: Peekable<B>,
    first: F,
}
impl<T, A: Iterator<Item = T>, B: Iterator<Item = T>, F: FnMut(&T, &T) -> bool> Iterator for Merge<A, B, F> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        match (self.a.peek(), self.b.peek()) {
            (Some(x), Some(y)) if (self.first)(x, y) => self.a.next(),
            (Some(_), None) => self.a.next(),
            _ => self.b.next(),
        }
    }
}
impl<T, A, B, F> FusedIterator for Merge<A, B, F>
where
    A: FusedIterator<Item = T>,
    B: FusedIterator<Item = T>,
    F: FnMut(&T, &T) -> bool,
{
}

#[derive(Debug, Clone)]
pub struct Permutations<T> {
    items: Vec<T>,
    state: Vec<usize>,
    started: bool,
}
pub fn permutations<T: Clone>(items: impl Into<Vec<T>>) -> Permutations<T> {
    let items = items.into();
    Permutations { state: (0..items.len()).collect(), items, started: false }
}
impl<T: Clone> Iterator for Permutations<T> {
    type Item = Vec<T>;
    fn next(&mut self) -> Option<Vec<T>> {
        if self.started {
            let i = self.state.windows(2).rposition(|w| w[0] < w[1])?;
            let j = self.state.iter().rposition(|&x| x > self.state[i])?;
            self.state.swap(i, j);
            self.state[i + 1..].reverse();
        }
        self.started = true;
        Some(self.state.iter().map(|&i| self.items[i].clone()).collect())
    }
}

fn combinations<T: Copy>(items: &[T], k: usize) -> Box<dyn Iterator<Item = Vec<T>> + '_> {
    if k == 0 {
        return Box::new(iter::once(vec![]));
    }
    Box::new((0..items.len()).flat_map(move |i| {
        combinations(&items[i + 1..], k - 1).map(move |mut rest| {
            rest.insert(0, items[i]);
            rest
        })
    }))
}

fn primes() -> impl Iterator<Item = u32> + Clone {
    let mut sieve: HashMap<u32, Vec<u32>> = HashMap::new();
    (2u32..).filter(move |n| match sieve.remove(n) {
        None => {
            if let Some(sq) = n.checked_mul(*n) {
                sieve.insert(sq, vec![*n]);
            }
            true
        }
        Some(factors) => {
            for f in factors {
                sieve.entry(n + f).or_default().push(f);
            }
            false
        }
    })
}

macro_rules! izip {
    ($a:expr $(,)?) => { ($a).into_iter().map(|a| (a,)) };
    ($a:expr, $b:expr $(,)?) => { ($a).into_iter().zip($b) };
    ($a:expr, $b:expr, $c:expr $(,)?) => { ($a).into_iter().zip($b).zip($c).map(|((a, b), c)| (a, b, c)) };
}

fn show<T: Debug>(label: &str, it: impl IntoIterator<Item = T>) {
    println!("{label:<12} {:?}", it.into_iter().collect::<Vec<T>>());
}

fn main() {
    show("chunked", (1..=8).chunked(3));
    println!("             {:?} {}", (1..=8).chunked(3).size_hint(), [0; 10].iter().chunked(4).len());
    show("windowed", "abcde".chars().windowed::<3>().map(|w| w.iter().collect::<String>()));
    show("too short", [1, 2].iter().windowed::<3>());
    show("dedup", [1, -1, 1, 2, 3, -3, 1].into_iter().dedup_by_key(|x: &i32| x.abs()));
    show("unique", "mississippi".chars().unique());
    show("merge", [1, 4, 6, 9].into_iter().merge_by(vec![2, 4, 5], |a, b| a <= b));
    show("groups", (1..=10).group_adjacent(|n| n * n % 5 > 1));
    show("intersperse", ["a", "b", "c"].into_iter().intersperse_with_fn(|| "-"));
    let mut n = 0;
    show("counting", [10, 20, 30].into_iter().intersperse_with_fn(|| { n += 1; n }));
    println!("joined       {:?} {:?}", (1..5).map(|x| x as f32 / 2.0).joined("; "), iter::empty::<u8>().joined(","));
    let dynamic: &mut dyn Iterator<Item = char> = &mut "xyz".chars().rev();
    println!("dyn joined   {}", dynamic.joined("+"));
    let mut counts: Vec<_> = "the cat the dog the end".split(' ').counts().into_iter().collect();
    counts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    show("counts", counts);
    println!("minmax       {:?} {:?}", [2.5, -1.0, 9.75].into_iter().minmax(), iter::empty::<i32>().minmax());
    println!("exactly_one  {:?} {:?} {:?}", iter::once(5).exactly_one(), (0..9).exactly_one(), "".chars().exactly_one());
    let mut it = 1..;
    let sum = it.fold_while(0, |acc, x| if acc + x > 50 { ControlFlow::Break(acc) } else { ControlFlow::Continue(acc + x) });
    println!("fold_while   {sum}, next is {:?}", it.next());
    show("cartesian", (1..3).cartesian(['a', 'b', 'c']).map(|(n, c)| format!("{c}{n}")));
    show("permutations", permutations("abc".chars().collect::<Vec<_>>()).map(|p| p.into_iter().collect::<String>()));
    println!("             {} {:?}", permutations([1, 2, 3, 4, 5]).count(), permutations::<u8>([]).collect::<Vec<_>>());
    show("combinations", combinations(&[1, 2, 3, 4], 2));
    println!("             {}", combinations(&[0u8; 8], 4).count());
    let p = primes();
    show("primes", p.clone().skip_while(|p| *p < 80).step_by(2).take(5));
    show("twins", p.windowed::<2>().filter(|[a, b]| b - a == 2).take(6).map(|w| (w[0], w[1])));
    show("izip", izip!(1.., "abc".chars(), [true, false, true]));
    show("izip1", izip!(["solo"]));

    let log = RefCell::new(vec![]);
    let taken: Vec<u64> = iter::successors(Some(1u64), |x| x.checked_mul(10)).tee_into(&log).take_while(|&x| x < 5000).collect();
    println!("tee          {taken:?} {:?}", log.borrow());
    let (small, big): (Vec<_>, Vec<_>) = log.take().into_iter().partition(|&x| x < 100);
    println!("partition    {small:?} {big:?} {}", log.borrow().is_empty());
    let (a, (b, c)): (Vec<i32>, (String, HashSet<bool>)) = [(1, ('x', true)), (2, ('y', true))].into_iter().unzip();
    println!("unzip        {a:?} {b:?} {c:?}");
    let v: Vec<i32> = (0..20).collect();
    println!("{:?}", v.iter().rev().skip(2).step_by(5).zip(v.chunks_exact(7).map(|c| c.iter().sum::<i32>())).collect::<Vec<_>>());
    println!("{:?}", v.iter().scan(1i32, |s, &x| { *s = s.checked_mul(x + 1)?; Some(*s) }).last());
    println!("{:?}", ["3", "x", "5"].iter().map(|s| s.parse::<i32>()).filter_map(Result::ok).sum::<i32>());
    println!("{:?}", ["3", "x", "5"].iter().map(|s| s.parse::<i32>()).sum::<Result<i32, _>>());
    println!("{:?}", v.iter().map(|x| x % 7).max_by_key(|x| (x % 3, -x)));
    println!("{}", v.iter().is_sorted() && !v.iter().rev().is_sorted_by(|a, b| a < b));
    let mut c = [1, 2, 3].iter().cycle().skip(4);
    println!("{:?} {:?}", c.nth(2), [[1, 2], [3, 4]].concat().iter().rev().chain(&[9]).copied().reduce(|a, b| a * 10 + b));
    let _: Vec<Vec<u8>> = iter::once(1).chunked(0).collect();
}
