// `extend` with references copies, or keeps them: what becomes of the list says which.
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, LinkedList, VecDeque};

fn name<T>(_: &T) -> &'static str {
    std::any::type_name::<T>()
}

trait Zero {
    fn zero() -> Self;
}

impl Zero for u32 {
    fn zero() -> u32 {
        0
    }
}

fn sum<N, C: Zero + Copy + std::ops::Add<Output = C>, I: IntoIterator<Item = (N, C)>>(it: I) -> C {
    let mut s = C::zero();
    for (_, c) in it {
        s = s + c;
    }
    s
}

fn lists() -> u32 {
    let mut a = Vec::new();
    a.extend(&Some(('a', 3u32)));
    a.extend(&vec![('a', 3u32)]);
    let mut b = VecDeque::new();
    b.extend(&[('a', 4u32)]);
    let mut c = HashSet::new();
    c.extend(&[('a', 5u32)]);
    let mut d = LinkedList::new();
    Extend::extend(&mut d, &[('a', 6u32)]);
    let mut e = BTreeSet::new();
    BTreeSet::extend(&mut e, &[('a', 7u32)]);
    println!("{} {} {} {} {}", name(&a), name(&b), name(&c), name(&d), name(&e));
    let sums: [u32; 5] = [sum(a), sum(b), sum(c), sum(d), sum(e)];
    sums.iter().sum()
}

fn maps() -> u32 {
    let mut a = HashMap::new();
    a.extend(&HashMap::from([('a', 3u32)]));
    let mut b = BTreeMap::new();
    b.extend([(&'a', &3u32)]);
    println!("{} {}", name(&a), name(&b));
    let sums: [u32; 2] = [sum(a), sum(b)];
    sums[0] + sums[1]
}

fn kept<'a>(words: &'a [String], pairs: &'a [(u8, u8)]) -> Vec<&'a (u8, u8)> {
    let mut w = Vec::new();
    w.extend(words);
    println!("{} {}", name(&w), w[0].len());
    let mut p = Vec::new();
    p.extend(pairs);
    p
}

#[derive(Clone, Copy, Debug)]
struct Point {
    x: i32,
}

fn copies() {
    let first = vec![Point { x: 1 }, Point { x: 2 }];
    let mut all = Vec::new();
    all.extend(&first);
    let list: &mut Vec<Point> = &mut all;
    list[0].x = 10;
    println!("{:?} {:?}", first, all);
}

fn steps(start: (i32, i32), known: Option<i32>) -> Vec<((i32, (i32, i32)), u32)> {
    let mut next = Vec::with_capacity(3);
    let mut e = |dir, cost| next.extend(&known.map(|k| ((k + start.0, dir), cost)));
    e((0, 1), 1);
    e((1, 0), 2);
    next
}

// Both ends of an `unzip` and a `partition` are filled the same way.
fn halves() {
    let pairs = [(1u8, 'a'), (2, 'b')];
    let (a, b): (Vec<_>, Vec<_>) = pairs.iter().map(|(n, c)| (n, c)).unzip();
    let (a, b): (Vec<u8>, Vec<&char>) = (a, b);
    println!("{:?} {:?} {} {}", a, b, name(&a), name(&b));
    let (x, y): (Vec<_>, Vec<_>) = [1u8, 2, 3].iter().partition(|n| **n > 1);
    let both: [Vec<u8>; 2] = [x, y];
    println!("{:?} {}", both, name(&both));
}

fn main() {
    println!("{} {}", lists(), maps());
    println!("{:?}", kept(&["ab".to_string()], &[(1, 2)]));
    copies();
    println!("{:?} {:?}", steps((1, 1), Some(4)), steps((1, 1), None));
    halves();
}
