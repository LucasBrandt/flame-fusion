// Iterators that do some of what std provides their own way: std's other methods, its adapters and its collections go
// through `fold`, `count`, `find` and so on where the real ones do, and through `next` where those do.
#![allow(unused, for_loops_over_fallibles)]
use std::collections::*;
use std::panic::catch_unwind;

#[derive(Clone)]
struct Loud {
    at: u32,
    end: u32,
}

impl Iterator for Loud {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        print!("n");
        if self.at == self.end {
            return None;
        }
        self.at += 1;
        Some(self.at - 1)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        print!("h");
        let n = (self.end - self.at) as usize;
        (n, Some(n))
    }
    fn fold<B, F: FnMut(B, u32) -> B>(self, init: B, mut f: F) -> B {
        print!("F(");
        let mut acc = init;
        for i in self.at..self.end {
            acc = f(acc, i + 100);
        }
        print!(")");
        acc
    }
    fn count(self) -> usize {
        print!("C");
        77
    }
    fn last(self) -> Option<u32> {
        print!("L");
        if self.at < self.end { Some(self.end + 200) } else { None }
    }
    fn nth(&mut self, n: usize) -> Option<u32> {
        print!("N{n}");
        self.at = (self.at + n as u32).min(self.end);
        if self.at == self.end {
            return None;
        }
        self.at += 1;
        Some(self.at + 300)
    }
    fn find<P: FnMut(&u32) -> bool>(&mut self, mut p: P) -> Option<u32> {
        print!("D(");
        while self.at < self.end {
            self.at += 1;
            let x = self.at + 400;
            if p(&x) {
                print!(")");
                return Some(x);
            }
        }
        print!(")");
        None
    }
    fn find_map<R, P: FnMut(u32) -> Option<R>>(&mut self, mut p: P) -> Option<R> {
        print!("M(");
        while self.at < self.end {
            self.at += 1;
            if let Some(x) = p(self.at + 500) {
                print!(")");
                return Some(x);
            }
        }
        print!(")");
        None
    }
}

impl DoubleEndedIterator for Loud {
    fn next_back(&mut self) -> Option<u32> {
        print!("b");
        if self.at == self.end {
            return None;
        }
        self.end -= 1;
        Some(self.end)
    }
    fn rfold<B, F: FnMut(B, u32) -> B>(self, init: B, mut f: F) -> B {
        print!("G(");
        let mut acc = init;
        for i in (self.at..self.end).rev() {
            acc = f(acc, i + 100);
        }
        print!(")");
        acc
    }
    fn nth_back(&mut self, n: usize) -> Option<u32> {
        print!("B{n}");
        self.end = self.end.saturating_sub(n as u32).max(self.at);
        if self.at == self.end {
            return None;
        }
        self.end -= 1;
        Some(self.end + 300)
    }
    fn rfind<P: FnMut(&u32) -> bool>(&mut self, mut p: P) -> Option<u32> {
        print!("T(");
        while self.at < self.end {
            self.end -= 1;
            let x = self.end + 400;
            if p(&x) {
                print!(")");
                return Some(x);
            }
        }
        print!(")");
        None
    }
}

impl ExactSizeIterator for Loud {
    fn len(&self) -> usize {
        print!("l");
        (self.end - self.at) as usize
    }
}

// Others of them.
struct Rare(u32);

impl Iterator for Rare {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        print!("n");
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some(self.0)
    }
    fn for_each<F: FnMut(u32)>(self, mut f: F) {
        print!("E(");
        for i in 0..self.0 {
            f(i + 600);
        }
        print!(")");
    }
    fn reduce<F: FnMut(u32, u32) -> u32>(self, mut f: F) -> Option<u32> {
        print!("R");
        let one = f(self.0, 700);
        Some(f(one, 701))
    }
    fn all<F: FnMut(u32) -> bool>(&mut self, mut f: F) -> bool {
        print!("A");
        f(self.0 + 800)
    }
    fn is_sorted_by<F: FnMut(&u32, &u32) -> bool>(self, mut f: F) -> bool {
        print!("S");
        f(&1, &2)
    }
}

fn it() -> Loud {
    Loud { at: 1, end: 6 }
}

macro_rules! ask {
    ($name:literal, $x:expr) => {
        print!("  {}: ", $name);
        let r = $x;
        println!(" {:?}", r);
    };
}

// Everything that uses an iterator up.
macro_rules! all {
    ($name:literal, $x:expr) => {
        println!("{}", $name);
        ask!("sum", $x.sum::<u32>());
        ask!("count", $x.count());
        ask!("last", $x.last());
        ask!("max", $x.max());
        ask!("min_by_key", $x.min_by_key(|x| x % 4));
        ask!("fold", $x.fold(String::new(), |a, b| a + &b.to_string()));
        ask!("reduce", $x.reduce(|a, b| a * 2 + b));
        ask!("for_each", $x.for_each(|x| print!("{x} ")));
        ask!("any", $x.any(|x| x == 3));
        ask!("find", $x.find(|x| x % 4 == 3));
        ask!("find_map", $x.find_map(|x| if x % 4 == 3 { Some(x) } else { None }));
        ask!("nth", $x.nth(1));
        ask!("partition", $x.partition::<Vec<u32>, _>(|x| x % 2 == 0));
        ask!("unzip", $x.map(|x| (x, x)).unzip::<u32, u32, Vec<_>, BTreeSet<_>>());
        ask!("Vec", $x.collect::<Vec<_>>());
        ask!("HashSet", $x.collect::<HashSet<_>>().len());
        ask!("LinkedList", $x.collect::<LinkedList<_>>());
        ask!("String", $x.map(|x| x.to_string()).collect::<String>());
        ask!("Option", $x.map(Some).collect::<Option<Vec<_>>>());
        ask!("extend", { let mut v = BTreeSet::new(); v.extend($x); v });
        ask!("eq", $x.eq(1..6u32));
        ask!("lt", $x.lt(1..6u32));
        ask!("is_sorted", $x.is_sorted());
        ask!("for", { let mut s = 0; for x in $x { s = s * 2 + x; } s });
    };
}

fn matrix() {
    all!("itself", it());
    all!("map", it().map(|x| x + 1));
    all!("filter", it().filter(|x| x % 2 == 1));
    all!("filter_map", it().filter_map(|x| if x % 2 == 0 { Some(x + 1) } else { None }));
    all!("enumerate", it().enumerate().map(|(i, x)| x + 10 * i as u32));
    all!("take", it().take(3));
    all!("skip", it().skip(1));
    all!("step_by", it().step_by(2));
    all!("chain", it().chain(it()));
    all!("flatten", vec![it(), it()].into_iter().flatten());
    all!("peekable", { let mut p = it().peekable(); p.peek(); p });
    all!("rev", it().rev());
    all!("filter rev", it().filter(|x| x % 2 == 1).rev());
    all!("take rev", it().take(3).rev());
    all!("skip rev", it().skip(1).rev());
    all!("step_by rev", it().step_by(2).rev());
    all!("flatten rev", vec![it(), it()].into_iter().flatten().rev());
    all!("skip_while", it().skip_while(|x| x % 3 != 0));
    all!("zip", it().zip(it()).map(|(a, b)| a + b));
    all!("Box", Box::new(it()));
    all!("&mut", (&mut it()));
    all!("by_ref", it().by_ref().map(|x| x + 1));
}

fn hidden() -> impl Iterator<Item = u32> {
    it()
}

fn generic<I: Iterator<Item = u32> + Clone>(i: I) {
    ask!("count", i.clone().count());
    ask!("fold", i.clone().fold(0, |a, b| a + b));
    ask!("by_ref", i.clone().by_ref().fold(0, |a, b| a + b));
    ask!("by_ref find", i.clone().by_ref().find(|x| x % 4 == 3));
    ask!("Box", Box::new(i.clone()).fold(0, |a, b| a + b));
    ask!("by its path", Iterator::count(i.clone()));
    ask!("&mut by its path", Iterator::count(&mut i.clone()));
    ask!("map", i.clone().map(|x| x + 1).sum::<u32>());
}

fn dynamic(i: &mut dyn Iterator<Item = u32>) {
    ask!("dyn next", i.next());
    ask!("dyn fold", i.fold(0, |a, b| a + b));
}

fn into<I: IntoIterator<Item = u32>>(i: I) -> usize {
    i.into_iter().count()
}

// One of the program's around another.
struct Wrap<I>(I);

impl<I: Iterator<Item = u32>> Iterator for Wrap<I> {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        self.0.next()
    }
    fn fold<B, F: FnMut(B, u32) -> B>(self, init: B, f: F) -> B {
        print!("W");
        self.0.fold(init, f)
    }
}

struct D(u32);

impl Drop for D {
    fn drop(&mut self) {
        print!("~{} ", self.0);
    }
}

struct Held {
    list: Vec<D>,
    name: &'static str,
}

impl Drop for Held {
    fn drop(&mut self) {
        print!("~{} ", self.name);
    }
}

impl Iterator for Held {
    type Item = D;
    fn next(&mut self) -> Option<D> {
        print!("n");
        self.list.pop()
    }
    fn fold<B, F: FnMut(B, D) -> B>(mut self, init: B, mut f: F) -> B {
        print!("F(");
        let mut acc = init;
        while let Some(x) = self.list.pop() {
            acc = f(acc, x);
        }
        print!(")");
        acc
    }
}

impl DoubleEndedIterator for Held {
    fn next_back(&mut self) -> Option<D> {
        print!("b");
        if self.list.is_empty() { None } else { Some(self.list.remove(0)) }
    }
}

fn held(name: &'static str) -> Held {
    Held { list: (1..5).map(D).collect(), name }
}

fn tried<R: std::fmt::Debug>(what: &str, f: impl FnOnce() -> R + std::panic::UnwindSafe) {
    print!("  {what}: ");
    println!("= {:?}", catch_unwind(f).ok());
}

fn drops() {
    tried("count", || held("a").count());
    tried("last", || held("a").last().map(|d| d.0));
    tried("reduce", || held("a").reduce(|a, b| if a.0 % 2 == 0 { a } else { b }).map(|d| d.0));
    tried("filter", || held("a").filter(|d| d.0 % 2 == 0).count());
    tried("chain", || held("a").chain(held("b")).for_each(|d| print!("{} ", d.0)));
    tried("flatten rev", || vec![held("a"), held("b")].into_iter().flatten().rev().for_each(|d| print!("{} ", d.0)));
    tried("skip", || held("a").skip(2).for_each(|d| print!("{} ", d.0)));
    tried("list", || held("a").collect::<LinkedList<_>>().len());
    tried("Box", || Box::new(held("a")).count());
    tried("&mut", || { let mut i = held("a"); let n = (&mut i).count(); print!("still "); n });
    tried("by_ref", || { let mut i = held("a"); let n = i.by_ref().take(2).count(); print!("still "); (n, i.count()) });
    tried("a panic", || held("a").fold(0, |a, d| if d.0 == 3 { panic!() } else { a + d.0 }));
    tried("a panic in map", || held("a").map(|d| if d.0 == 3 { panic!() } else { d.0 }).sum::<u32>());
    tried("a panic in chain", || held("a").chain(held("b")).for_each(|d| if d.0 == 3 { panic!() }));
    tried("a panic in flatten", || vec![held("a"), held("b")].into_iter().flatten().for_each(|d| if d.0 == 3 { panic!() }));
    // The closure that `map` has goes into the one that `fold` gets, and that goes before the iterator.
    tried("closure", || { let j = held("j"); held("a").map(move |d| d.0 + j.list.len() as u32).sum::<u32>() });
}

// One that says two things about its length.
struct Unsure;

impl Iterator for Unsure {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        None
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (1, Some(5))
    }
}

impl ExactSizeIterator for Unsure {}

fn main() {
    std::panic::set_hook(Box::new(|_| print!("!")));
    matrix();
    println!("others");
    ask!("sum", Rare(3).sum::<u32>());
    ask!("for_each", Rare(3).map(|x| x + 1).for_each(|x| print!("{x} ")));
    ask!("LinkedList", Rare(3).collect::<LinkedList<_>>());
    ask!("max", Rare(3).max());
    ask!("min_by", Rare(3).min_by(|a, b| b.cmp(a)));
    ask!("is_sorted", Rare(3).is_sorted());
    println!("generic");
    generic(it());
    println!("impl");
    ask!("count", hidden().count());
    ask!("find", hidden().find(|x| x % 4 == 3));
    ask!("max", hidden().max());
    dynamic(&mut it());
    println!("{} {} {}", into(it()), into(&mut it()), into(Box::new(it())));
    let f: fn(Loud) -> usize = Loud::count;
    println!("{} {:?}", f(it()), vec![it(), it()].into_iter().map(Iterator::count).collect::<Vec<_>>());
    println!("{:?}", Wrap(it()).map(|x| x * 2).sum::<u32>());
    println!("{:?}", Wrap(Wrap(vec![1, 2, 3].into_iter())).max());
    println!("{:?}", Wrap(&mut it()).count());
    println!("dropped");
    drops();
    tried("len", || Unsure.len());
    tried("len of skip", || Unsure.skip(1).len());
}
