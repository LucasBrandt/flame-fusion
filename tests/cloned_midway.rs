// A clone of an iterator has clones of whatever the iterator owns: also of what it is in the middle of.
use std::cell::RefCell; use std::collections::*;
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)] struct S(Vec<i32>);
fn s(n: i32) -> S { S(vec![n]) }
fn try_both<I: Iterator<Item = S> + Clone>(what: &str, mut i: I) {
    let first = i.next();
    let mut j = i.clone();
    let mut a = i.next(); if let Some(a) = &mut a { a.0.push(7) }
    let mut b = i.next_or(); if let Some(b) = &mut b { b.0.push(8) }
    println!("{what}: {first:?} {a:?} {b:?} | {:?} {:?} {:?}", j.next(), j.next(), j.next());
}
trait NextOr: Iterator { fn next_or(&mut self) -> Option<Self::Item> { self.next() } }
impl<I: Iterator> NextOr for I {}
fn list() -> Vec<S> { vec![s(1), s(2), s(3)] }
fn main() {
    try_both("flatten", vec![list(), list()].into_iter().flatten());
    try_both("array", [[s(1), s(2)], [s(3), s(4)]].into_iter().flatten());
    try_both("array map", (0..2).flat_map(|n| [s(n), s(n + 1)]));
    try_both("deque", (0..2).flat_map(|n| VecDeque::from(vec![s(n), s(n + 1)])));
    try_both("linked", (0..2).flat_map(|n| LinkedList::from([s(n), s(n + 1)])));
    try_both("heap", (0..2).flat_map(|n| BinaryHeap::from(vec![s(n), s(n + 1)])));
    try_both("option", (0..3).flat_map(|n| Some(s(n))));
    try_both("nested", vec![vec![list()], vec![list()]].into_iter().flatten().flatten());
    try_both("map", (0..2).flat_map(|n| list().into_iter().map(move |mut x| { x.0.push(n); x })));
    try_both("chain", list().into_iter().take(1).chain(LinkedList::from([s(5), s(6)])));
    try_both("chain heap", None.into_iter().chain(BinaryHeap::from(vec![s(5), s(6), s(7)])));
    try_both("zip", list().into_iter().zip(LinkedList::from([s(5), s(6), s(7)])).map(|(_, b)| b));
    try_both("linked itself", LinkedList::from([s(5), s(6), s(7)]).into_iter());
    try_both("scan", list().into_iter().scan(s(0), |st, x| { st.0.push(x.0[0]); Some(st.clone()) }));
    try_both("peekable", { let mut p = vec![list(), list()].into_iter().flatten().peekable(); p.peek(); p });
    try_both("from a function", vec![1, 2].into_iter().flat_map(made));
    try_both("cycle", vec![vec![s(1), s(2)]].into_iter().flatten().cycle());
    try_both("fuse", vec![list()].into_iter().flatten().fuse().skip(1).step_by(1));
    let mut back = vec![list(), list()].into_iter().flatten();
    back.next_back();
    let mut again = back.clone();
    back.next_back().unwrap().0.push(9);
    let mut x = back.next_back().unwrap(); x.0.push(9);
    println!("{:?} {:?} {:?}", x, again.next_back(), again.next_back());
    let mut i = vec![vec![RefCell::new(1), RefCell::new(2)]].into_iter().flatten(); i.next();
    let mut j = i.clone(); let a = i.next().unwrap(); *a.borrow_mut() = 5; println!("{:?} {:?}", a, j.next());
}
fn made(n: i32) -> Vec<S> { vec![s(n), s(n * 10)] }
