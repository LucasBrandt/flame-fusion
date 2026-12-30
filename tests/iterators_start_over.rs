// `*iter = other`, swap, replace and take of iterators, half used and whole, of one kind and of several behind one type.
use std::collections::{BTreeMap, VecDeque};
use std::iter::Peekable;
use std::mem;

struct D(i32);

impl Drop for D {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Product<'a> {
    a: std::slice::Iter<'a, u8>,
    b: std::slice::Iter<'a, u8>,
    whole: std::slice::Iter<'a, u8>,
    now: Option<&'a u8>,
}

impl<'a> Iterator for Product<'a> {
    type Item = (u8, u8);
    fn next(&mut self) -> Option<(u8, u8)> {
        loop {
            let a = *self.now?;
            if let Some(b) = self.b.next() {
                return Some((a, *b));
            }
            self.b = self.whole.clone();
            self.now = self.a.next();
        }
    }
}

fn product<'a>(a: &'a [u8], b: &'a [u8]) -> Product<'a> {
    let mut a = a.iter();
    let now = a.next();
    Product { a, b: b.iter(), whole: b.iter(), now }
}

fn refill<I: Iterator + Clone>(it: &mut I, whole: &I, n: usize) -> Vec<I::Item> {
    let mut out = Vec::new();
    for _ in 0..n {
        match it.next() {
            Some(x) => out.push(x),
            None => *it = whole.clone(),
        }
    }
    out
}

fn main() {
    println!("{:?}", product(&[1, 2, 3], &[4, 5]).collect::<Vec<_>>());
    println!("{:?}", product(&[1, 2], &[]).count());

    let v = vec![1, 2, 3];
    println!("{:?}", refill(&mut v.iter(), &v.iter(), 9));
    let twice = |x: &i32| x * 2;
    let whole = v.iter().map(twice).rev().peekable();
    println!("{:?}", refill(&mut whole.clone(), &whole, 9));
    println!("{:?}", refill(&mut (0..3), &(5..7), 9));
    println!("{:?}", refill(&mut "añb".chars(), &"añb".chars(), 8));
    let map = BTreeMap::from([(1, 'a'), (2, 'b')]);
    println!("{:?}", refill(&mut map.iter(), &map.iter(), 6));

    let (mut a, mut b) = (v.iter().skip(1), v.iter().skip(2));
    a.next();
    mem::swap(&mut a, &mut b);
    println!("{:?} {:?}", a.next(), b.next());
    println!("{:?} {:?}", a.next(), b.next());

    let mut p: Peekable<std::vec::IntoIter<D>> = vec![D(1), D(2), D(3)].into_iter().peekable();
    p.peek();
    println!("replacing");
    p = vec![D(4), D(5)].into_iter().peekable();
    println!("replaced");
    let old = mem::replace(&mut p, Vec::new().into_iter().peekable());
    println!("{}", old.len());
    for d in old {
        println!("got {}", d.0);
    }
    println!("{}", p.next().is_none());

    let mut q: VecDeque<i32> = (0..4).collect();
    let mut some: Box<dyn Iterator<Item = i32>> = Box::new(q.drain(1..3));
    println!("{:?}", some.next());
    some = Box::new([7, 8].into_iter().chain(Some(9)));
    println!("{:?}", some.collect::<Vec<_>>());
    println!("{:?}", q);

    let mut words = "a b c".split(' ');
    words.next();
    let kept = words.clone();
    words = "x,y".split(' ');
    println!("{:?} {:?}", words.collect::<Vec<_>>(), kept.collect::<Vec<_>>());
    let mut c = v.iter().cycle().take(5);
    c.nth(3);
    let rest = mem::replace(&mut c, v.iter().cycle().take(2));
    println!("{:?} {:?}", rest.collect::<Vec<_>>(), c.collect::<Vec<_>>());
}
