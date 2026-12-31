// Whether what a flat_map goes through has one item at most is up to its type, wherever it comes from: std folds it in another way then.
#![allow(warnings)]
use std::iter::{self, once, Once, Empty, Map};
struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("  drop {}", self.0); } }
fn f() { print!(""); }
fn named(x: i32) -> Once<i32> { once(x) }
fn hidden(x: i32) -> impl Iterator<Item = i32> { once(x) }
fn hidden2(x: i32) -> impl Iterator<Item = i32> { hidden(x).map(|x| x + 1).filter(|x| *x > 0) }
fn hidden3(x: i32) -> impl Iterator<Item = i32> { if x > 100 { return once(x); } let y = once(x); y }
fn many(x: i32) -> impl Iterator<Item = i32> { vec![x].into_iter() }
fn many2(x: i32) -> impl Iterator<Item = i32> { once(x).chain(once(x)) }
fn vec(x: i32) -> std::vec::IntoIter<i32> { vec![x].into_iter() }
fn opt(x: i32) -> std::option::IntoIter<i32> { Some(x).into_iter() }
fn res(x: i32) -> std::result::IntoIter<i32> { Ok::<i32, ()>(x).into_iter() }
fn arr1(x: i32) -> std::array::IntoIter<i32, 1> { [x].into_iter() }
fn arr2(x: i32) -> std::array::IntoIter<i32, 2> { [x, x].into_iter() }
fn mapped(x: i32) -> Map<Once<i32>, fn(i32) -> i32> { fn id(x: i32) -> i32 { x } once(x).map(id as fn(i32) -> i32) }
fn mappedv(x: i32) -> Map<std::vec::IntoIter<i32>, fn(i32) -> i32> { fn id(x: i32) -> i32 { x } vec![x].into_iter().map(id as fn(i32) -> i32) }
fn boxed(x: i32) -> Box<dyn Iterator<Item = i32>> { Box::new(once(x)) }
struct S { it: Once<i32>, v: std::vec::IntoIter<i32> }
trait Mk { type It: Iterator<Item = i32>; fn mk(&self, x: i32) -> Self::It; }
struct M1; struct M2;
impl Mk for M1 { type It = Once<i32>; fn mk(&self, x: i32) -> Once<i32> { once(x) } }
impl Mk for M2 { type It = std::vec::IntoIter<i32>; fn mk(&self, x: i32) -> Self::It { vec![x].into_iter() } }
fn through<M: Mk>(m: M, src: Vec<i32>, what: &str) { t(what, src, |it, d, e| { it.flat_map(move |x| { let _ = &d; m.mk(x) }).for_each(move |_| { let _ = &e; }) }) }
fn gen<U: Iterator<Item = i32>>(g: impl Fn(i32) -> U, src: Vec<i32>, what: &str) { t(what, src, move |it, d, e| { it.flat_map(move |x| { let _ = &d; g(x) }).for_each(move |_| { let _ = &e; }) }) }
fn gen2<I: Iterator<Item = U>, U: Iterator<Item = i32>>(i: I, what: &str) { println!("{what}"); let d = D("map"); let e = D("consumer"); i.map(move |x| { let _ = &d; x }).flatten().for_each(move |_| { let _ = &e; }); }
fn t(what: &str, src: Vec<i32>, g: impl FnOnce(std::vec::IntoIter<i32>, D, D)) { println!("{what} {}", src.len()); g(src.into_iter(), D("adapter"), D("consumer")); }
macro_rules! go { ($($what:literal: $x:ident => $e:expr;)*) => { $( for src in [vec![], vec![1, 2]] {
    t($what, src.clone(), |it, d, e| { it.flat_map(move |$x| { let _ = &d; $e }).for_each(move |_| { let _ = &e; }) });
    t(concat!($what, " fold"), src.clone(), |it, d, e| { it.flat_map(move |$x| { let _ = &d; $e }).fold(0, move |_, _| { let _ = &e; 1 }); });
    t(concat!($what, " all"), src.clone(), |it, d, e| { it.flat_map(move |$x| { let _ = &d; $e }).all(move |_| { let _ = &e; true }); });
    t(concat!($what, " map"), src, |it, d, e| { it.map(move |$x| { let _ = &d; $e }).flatten().for_each(move |_| { let _ = &e; }) });
} )* } }
fn main() {
    go! {
        "direct": x => once(x);
        "variable": x => { let o = once(x); f(); o };
        "variable2": x => { let o = once(x); let p = o.map(|x| x); f(); p };
        "mutvar": x => { let mut o = once(x); o.next(); o };
        "varvec": x => { let o = vec![x].into_iter(); f(); o };
        "varopt": x => { let o = Some(x); f(); o };
        "varoptit": x => { let o = Some(x).into_iter(); f(); o };
        "named": x => named(x);
        "hidden": x => hidden(x);
        "hidden2": x => hidden2(x);
        "hidden3": x => hidden3(x);
        "many": x => many(x);
        "many2": x => many2(x);
        "vec": x => vec(x);
        "opt": x => opt(x);
        "res": x => res(x);
        "arr1": x => arr1(x);
        "arr2": x => arr2(x);
        "mapped": x => mapped(x);
        "mappedv": x => mappedv(x);
        "boxed": x => boxed(x);
        "field": x => S { it: once(x), v: vec![].into_iter() }.it;
        "fieldv": x => S { it: once(x), v: vec![].into_iter() }.v;
        "late": x => { let o; if x > 0 { o = once(x); } else { o = iter::once(3); } o };
        "tuple": x => { let (a, b) = (once(x), vec![x].into_iter()); a };
        "tuple2": x => { let (a, b) = (once(x), vec![x].into_iter()); b };
        "typed": x => { let o: Once<i32> = Default::default_or(x); o };
        "rev": x => once(x).rev();
        "take": x => once(x).take(1);
        "chain": x => once(x).chain(None);
        "closure": x => (|y| once(y))(x);
        "clone": x => once(x).clone();
        "empty": x => iter::empty::<i32>();
        "copied": x => Some(&x).copied().into_iter();
    }
    for src in [vec![], vec![1, 2]] {
        through(M1, src.clone(), "M1");
        through(M2, src.clone(), "M2");
        gen(|x| once(x), src.clone(), "gen once");
        gen(|x| vec![x].into_iter(), src.clone(), "gen vec");
        gen(named, src.clone(), "gen named");
        gen(vec, src.clone(), "gen fnvec");
        gen2(src.clone().into_iter().map(once), "gen2 once");
        gen2(src.clone().into_iter().map(|x| vec![x].into_iter()), "gen2 vec");
        let mk = |x: i32| once(x);
        t("local closure", src.clone(), |it, d, e| { it.flat_map(move |x| { let _ = &d; mk(x) }).for_each(move |_| { let _ = &e; }) });
        t("list", src.clone(), |it, d, e| { let l: Vec<Once<i32>> = it.map(|x| once(x)).collect(); l.into_iter().map(move |x| { let _ = &d; x }).flatten().for_each(move |_| { let _ = &e; }) });
        t("list2", src.clone(), |it, d, e| { let l = vec![once(1), once(2)]; l.into_iter().map(move |x| { let _ = &d; x }).flatten().for_each(move |_| { let _ = &e; }) });
        t("array", src.clone(), |it, d, e| { [once(1), once(2)].into_iter().map(move |x| { let _ = &d; x }).flatten().for_each(move |_| { let _ = &e; }) });
    }
}
trait DefOr { fn default_or(x: i32) -> Once<i32> { once(x) } }
impl DefOr for Once<i32> {}
struct Default; impl Default { fn default_or(x: i32) -> Once<i32> { <Once<i32> as DefOr>::default_or(x) } }
