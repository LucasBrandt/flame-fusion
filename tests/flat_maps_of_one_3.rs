// More of flat_maps_of_one_2.rs: arrays, traits, generic functions, and what `size_hint` says.
#![allow(warnings)]
use std::iter::{self, once, Once};
struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("  drop {}", self.0); } }
fn t(what: &str, src: Vec<i32>, g: impl FnOnce(std::vec::IntoIter<i32>, D, D)) { println!("{what} {}", src.len()); g(src.into_iter(), D("adapter"), D("consumer")); }
macro_rules! go { ($($what:literal: $x:ident => $e:expr;)*) => { $( for src in [vec![], vec![1, 2]] {
    t($what, src.clone(), |it, d, e| { it.flat_map(move |$x| { let _ = &d; $e }).for_each(move |_| { let _ = &e; }) });
    t(concat!($what, " map"), src, |it, d, e| { it.map(move |$x| { let _ = &d; $e }).flatten().for_each(move |_| { let _ = &e; }) });
} )* } }
static A1: [i32; 1] = [1]; static O: Option<i32> = Some(4); static V: [Option<i32>; 2] = [None, Some(1)];
fn gen<I>(i: I) -> impl Iterator<Item = I::Item> where I: Iterator { i.map(|x| x) }
fn gent<T: 'static>(x: T) -> impl IntoIterator<Item = T> { Some(x) }
fn gentv<T: 'static>(x: T) -> impl IntoIterator<Item = T> { vec![x] }
struct S; impl S { fn one(&self, x: i32) -> impl Iterator<Item = i32> { once(x) } fn two(&self, x: i32) -> impl Iterator<Item = i32> { x..x + 1 } }
trait Own { fn own(&self, x: i32) -> impl Iterator<Item = i32>; fn def(&self, x: i32) -> impl Iterator<Item = i32> { once(x) } }
impl Own for S { fn own(&self, x: i32) -> impl Iterator<Item = i32> { once(x) } }
struct Q; impl Own for Q { fn own(&self, x: i32) -> impl Iterator<Item = i32> { vec![x].into_iter() } }
fn dy(o: &impl Own, w: &str) { for src in [vec![], vec![1, 2]] { t(w, src.clone(), |it, d, e| it.flat_map(|x| { let _ = &d; o.own(x) }).for_each(move |_| { let _ = &e; })); 
  t(w, src, |it, d, e| it.flat_map(move |x| { let _ = &d; o.def(x) }).for_each(move |_| { let _ = &e; })); } }
struct Mine(Option<i32>); impl Iterator for Mine { type Item = i32; fn next(&mut self) -> Option<i32> { self.0.take() } }
fn rec(n: i32) -> Box<dyn Iterator<Item = i32>> { if n == 0 { Box::new(iter::empty()) } else { Box::new(once(n).chain(rec(n - 1))) } }
fn main() { hints();
    go! {
        "refarr": x => { let _ = x; A1.iter() };
        "refarr2": x => { let _ = x; &A1 };
        "refarr3": x => { let _ = x; let a = &A1; a.into_iter() };
        "refopt": x => { let _ = x; O.iter() };
        "refopt2": x => { let _ = x; &O };
        "refopt3": x => { let _ = x; O.iter().copied() };
        "refopt4": x => { let _ = x; O.iter().rev() };
        "arr": x => [x];
        "arr2": x => [x, x];
        "arrmap": x => [x].map(|x| x);
        "gen one": x => gen(once(x));
        "gen vec": x => gen(vec![x].into_iter());
        "gent": x => gent(x);
        "gentv": x => gentv(x);
        "gent it": x => gent(x).into_iter();
        "S one": x => S.one(x);
        "S two": x => S.two(x);
        "S own": x => S.own(x);
        "S def": x => S.def(x);
        "Q own": x => Q.own(x);
        "mine": x => Mine(Some(x));
        "rec": x => rec(x);
        "ok": x => if x > 5 { Ok(x) } else { Err(D("err")) };
        "ok it": x => if x > 5 { Ok(x) } else { Err(D("err")) }.into_iter();
        "ok ok": x => "7".parse::<i32>().ok();
        "enumerate": x => once(x).enumerate();
        "inspect": x => once(x).inspect(|_| ());
        "map map": x => { let i = once(x).map(|x| x); let i = i.map(|x| x + 1); f(); i.filter_map(|x| Some(x)) };
        "peek": x => { let mut p = once(x).peekable(); p.peek(); p };
        "range": x => { let r = 0..x; r };
        "chars": x => { let c = "ab".chars(); let _ = x; c };
        "successors": x => iter::successors(Some(x), |_| None);
        "from_fn": x => { let mut o = Some(x); iter::from_fn(move || o.take()) };
        "repeat_n": x => iter::repeat_n(x, 1);
    }
    dy(&S, "dy S"); dy(&Q, "dy Q");
    for src in [vec![], vec![1, 2]] {
        t("by_ref", src.clone(), |it, d, e| { let mut o = [once(1), once(2)]; o.iter_mut().map(move |x| { let _ = &d; x }).flatten().for_each(move |_| { let _ = &e; }) });
        t("statics", src.clone(), |it, d, e| { V.iter().map(move |x| { let _ = &d; x }).flatten().for_each(move |_| { let _ = &e; }) });
        t("rev", src.clone(), |it, d, e| { it.flat_map(move |x| { let _ = &d; let o = once(x); o }).rev().for_each(move |_| { let _ = &e; }) });
        t("rfold", src.clone(), |it, d, e| { it.flat_map(move |x| { let _ = &d; let o = once(x); o }).rfold((), move |_, _| { let _ = &e; }) });
        t("sum", src.clone(), |it, d, e| { println!("{}", it.map(move |x| { let _ = &e; x }).flat_map(move |x| { let _ = &d; let o = once(x); o }).sum::<i32>()) });
        t("twice", src.clone(), |it, d, e| { it.flat_map(move |x| { let _ = &d; let o = once(x); o.map(once) }).flatten().for_each(move |_| { let _ = &e; }) });
    }
}
fn f() {}

fn one_of(x: i32) -> impl Iterator<Item = i32> { once(x) }
static A: [i32; 1] = [1];
fn hints() {
    println!("{:?}", (0..3).flat_map(|x| { let o = once(x); o }).size_hint());
    println!("{:?}", (0..3).flat_map(one_of).size_hint());
    println!("{:?}", (0..3).flat_map(|x| one_of(x)).size_hint());
    println!("{:?}", (0..3).flat_map(|x| &A).size_hint());
    println!("{:?}", (0..3).flat_map(|x| A.iter().map(|x| x)).size_hint());
    println!("{:?}", (0..3).flat_map(|x| vec![x]).size_hint());
    println!("{:?}", (0..3).flat_map(|x| { let v = vec![x]; v.into_iter() }).size_hint());
    let v: Vec<i32> = (0..3).flat_map(|x| { let o = once(x); o }).collect(); println!("{:?}", v.capacity());
    let v: Vec<i32> = (0..30).flat_map(one_of).collect(); println!("{:?}", v.capacity());
}
