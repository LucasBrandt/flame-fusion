// What iterators drop, when, and in which order: chains that are cut short, asked from both ends, cloned, or left by a panic.
use std::cell::Cell;
use std::collections::VecDeque;
use std::iter;

thread_local!(static N: Cell<i32> = Cell::new(0));

fn tick() {
    N.with(|n| {
        n.set(n.get() - 1);
        if n.get() == 0 {
            print!("!! ");
            panic!("tick")
        }
    })
}

#[derive(Debug, PartialEq, PartialOrd, Eq, Ord)]
struct D(i32);

impl Drop for D {
    fn drop(&mut self) {
        print!("~{} ", self.0)
    }
}

impl Clone for D {
    fn clone(&self) -> D {
        tick();
        print!("c{} ", self.0);
        D(self.0 + 100)
    }
}

fn ds(n: i32) -> Vec<D> {
    (0..n).map(D).collect()
}

fn t(s: &str) {
    tick();
    print!("{s} ")
}

fn show<T: std::fmt::Debug>(x: T) {
    print!("{x:?} ");
}

struct It {
    a: i32,
    b: i32,
}

impl Iterator for It {
    type Item = D;
    fn next(&mut self) -> Option<D> {
        t("n");
        if self.a == self.b {
            return None;
        }
        self.a += 1;
        Some(D(self.a - 1))
    }
}

impl Drop for It {
    fn drop(&mut self) {
        print!("~It ")
    }
}

// Nothing to reduce, but something to let go.
fn reduce_nothing() {
    show(It { a: 0, b: 1 }.skip(3).reduce(|a, _| a));
    show(ds(0).into_iter().zip(ds(3)).reduce(|a, _| a));
}

fn reduce_some() {
    show(ds(4).into_iter().map(|x| { t("m"); x }).reduce(|a, b| { t("r"); if a.0 % 2 == 1 { a } else { b } }));
}

// `fuse` lets go of what is through only if that might start again.
fn fused() {
    let mut it = ds(3).into_iter().take_while(|x| x.0 < 1).fuse();
    show(it.next());
    show(it.next());
    show(it.next());
    t("still there");
    drop(it);
    let mut it = It { a: 0, b: 1 }.fuse();
    show(it.next());
    show(it.next());
    t("gone");
    show(it.next());
}

fn peeked() {
    let mut it = ds(6).into_iter().map(|x| { t("m"); x }).peekable();
    show(it.peek());
    show(it.nth(2));
    show(it.peek());
    show(it.last());
    let mut it = ds(3).into_iter().peekable();
    it.peek();
    show(it.count());
}

// Whatever is left out at the end goes from the front.
fn from_the_back() {
    show(ds(5).into_iter().nth_back(2));
    show(VecDeque::from(ds(3)).into_iter().nth_back(3));
    show([D(7), D(8), D(9)].into_iter().rev().nth(1));
    show(ds(3).into_iter().rev().chain(ds(4)).nth_back(2));
    show(ds(6).into_iter().take(4).nth_back(1));
    show(ds(6).into_iter().skip(2).nth_back(4));
}

fn around() {
    let mut it = ds(2).into_iter().cycle();
    show(it.nth(4));
    show(it.by_ref().take(3).collect::<Vec<_>>());
    drop(it);
    show(iter::once(D(40)).take(0).cycle().take(6).max());
}

fn cloned_half() {
    let mut it = ds(3).into_iter().chain(ds(2)).zip(1..);
    show(it.next());
    let c = it.clone();
    show(c.count());
}

fn last_of_each() {
    let mut it = vec![ds(2), ds(0), ds(3)].into_iter().flat_map(|v| v.into_iter().map(|x| { t("m"); x }));
    show(it.next());
    show(it.last());
}

fn best() {
    show(ds(4).into_iter().map(|x| { t("m"); x }).max_by_key(|x| { t("k"); x.0 % 3 }));
    show(It { a: 0, b: 2 }.min());
}

fn user_owned() {
    show(It { a: 0, b: 3 }.filter(|x| { t("f"); x.0 != 1 }).collect::<Vec<_>>());
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for f in [reduce_nothing, reduce_some, fused, peeked, from_the_back, around, cloned_half, last_of_each, best, user_owned] {
        // Once whole, then once for each thing it does, with that one panicking.
        for n in 0..80 {
            N.with(|x| x.set(n));
            let r = std::panic::catch_unwind(f);
            println!("{}", if r.is_ok() { "ok" } else { "caught" });
            if n > 0 && N.with(|x| x.replace(0)) > 0 {
                break;
            }
        }
    }
}
