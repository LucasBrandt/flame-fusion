// Names that mean something to Ruby, and names that look like variables.
mod p4 {
use std::cell::RefCell; use std::collections::HashMap;
fn one(x: i32) -> i32 { x + 1 }
trait Shape { fn area(&self) -> f64; fn name(&self) -> String { "shape".into() } }
struct S(f64); impl Shape for S { fn area(&self) -> f64 { self.0 } }
struct It { n: u32 } impl It { fn next(&mut self) -> &'static str { "inherent" } fn cmp(&self, _o: &It) -> &'static str { "icmp" } fn fmt(&self) -> i32 { 3 } fn hash(&self) -> i32 { 4 } fn drop(&self) -> i32 { 5 } fn eq(&self, _: i32) -> i32 { 6 } fn clone(&self) -> i32 { 8 } fn to_s(&self) -> i32 { 9 } fn to_string(&self) -> i32 { 10 } fn to_str(&self) -> &str { "ts" } fn to_ary(&self) -> i32 { 1 } fn to_a(&self) -> i32 { 1 } fn to_hash(&self) -> i32 { 1 } fn to_proc(&self) -> i32 { 1 } fn call(&self) -> i32 { 1 } fn each(&self) -> i32 { 1 } fn begin(&self) -> i32 { 11 } fn end(&self) -> i32 { 12 } fn new() -> It { It { n: 0 } } fn inspect(&self) -> i32 { 13 } fn respond_to(&self) -> i32 { 14 } fn nil(&self) -> i32 { 15 } }
impl Iterator for It { type Item = u32; fn next(&mut self) -> Option<u32> { self.n += 1; if self.n < 4 { Some(self.n) } else { None } } }
impl PartialEq for It { fn eq(&self, o: &It) -> bool { self.n == o.n } }
impl std::fmt::Display for It { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "It{}", self.n) } }
impl Drop for It { fn drop(&mut self) { println!("dropped {}", self.n); } }
fn pair(v: Vec<(It, i32)>) { for (a, b) in &v { println!("{} {}", a, b); } let k: Vec<&It> = v.iter().map(|(a, _)| a).collect(); println!("{}", k.len()); }
pub fn main() {
    let mut i = It::new(); println!("{} {} {} {} {} {} {} {} {}", i.next(), It::cmp(&i, &It { n: 9 }), i.fmt(), i.hash(), i.drop(), It::eq(&i, 3), i.clone(), i.to_s(), i.to_string());
    println!("{} {} {} {} {} {}", i.to_str(), i.begin(), i.end(), It::inspect(&i), i.respond_to(), i.nil());
    println!("{:?} {}", Iterator::next(&mut i), i == It { n: 1 });
    println!("{}", i); let s: u32 = i.by_ref().sum(); println!("{}", s);
    pair(vec![(It::new(), 3)]);
    let v = vec![It { n: 1 }]; for x in v.iter().zip(vec![1]) { let (a, b) = x; println!("{} {}", a, b); }
    let v2 = vec![vec![It { n: 1 }], vec![It { n: 2 }]]; let f: Vec<It> = v2.into_iter().flatten().collect(); println!("{}", f.len());
    f.iter().for_each(|x| println!("{}", x.to_str()));
}
}

mod p6 {
mod a_b { pub fn c() -> i32 { 1 } pub struct D; pub const E: i32 = 1; impl D { pub fn n(&self) -> i32 { 1 } } }
mod a { pub mod b { pub fn c() -> i32 { 2 } pub struct D; pub const E: i32 = 2; impl D { pub fn n(&self) -> i32 { 2 } } } pub fn b_c() -> i32 { 3 } pub fn swap(x: i32) -> i32 { x * 2 } }
fn b_c() -> i32 { 4 } fn a_b_c() -> i32 { 5 } struct AbD; struct ABD; impl AbD { fn n(&self) -> i32 { 3 } } impl ABD { fn n(&self) -> i32 { 4 } }
fn zip(x: i32) -> i32 { x + 100 } fn swap(x: i32) -> i32 { x + 200 } fn from_fn(x: i32) -> i32 { x } fn identity(x: i32) -> i32 { x + 1000 } fn id() -> i32 { 77 }
fn to_ary(x: i32) -> i32 { x } fn to_str(x: i32) -> i32 { x } fn to_hash() {} fn to_proc() {} fn inherited() {} fn method_added(_x: i32) {} fn respond_to_missing() {} fn to_int() {} fn coerce() {} fn exception() {} fn message() {} fn backtrace() {}
struct Hk; impl Hk { fn method_added(x: i32) -> i32 { x } fn const_missing(x: i32) -> i32 { x } fn included() -> i32 { 1 } fn singleton_method_added(x: i32) -> i32 { x } fn attr_accessor(x: i32) -> i32 { x } fn alias_method() -> i32 { 1 } fn prepend() -> i32 { 1 } fn extended() -> i32 { 1 } fn undef_method() -> i32 { 3 } fn define(x: i32) -> i32 { x } fn after(&self) -> i32 { 1 } fn zz() -> i32 { 1 } }
pub fn main() {
    println!("{} {} {} {} {}", a_b::c(), a::b::c(), a::b_c(), b_c(), a_b_c());
    println!("{} {} {} {}", a_b::D.n(), a::b::D.n(), AbD.n(), ABD.n()); println!("{} {}", a_b::E, a::b::E);
    let mut x = 1; let mut y = 2; std::mem::swap(&mut x, &mut y); println!("{} {} {} {}", x, y, swap(1), a::swap(1));
    println!("{:?}", std::iter::zip([1, 2], ["a", "b"]).collect::<Vec<_>>()); println!("{}", zip(1));
    println!("{} {} {}", std::convert::identity(5), identity(5), id()); println!("{:?}", std::array::from_fn::<i32, 3, _>(|i| i as i32 * 2)); println!("{}", from_fn(1));
    println!("{} {}", to_ary(1), to_str(2)); let v = vec![(1, "a"), (2, "b")]; for (p, q) in &v { println!("{} {}", p, q); } println!("{}", vec!["a".to_string(), "b".to_string()].join("-"));
    println!("{} {} {} {} {} {} {} {} {} {}", Hk::method_added(1), Hk::const_missing(2), Hk::included(), Hk::singleton_method_added(3), Hk::attr_accessor(4), Hk::alias_method(), Hk::prepend(), Hk::extended(), Hk::undef_method(), Hk::define(3)); println!("{}", Hk.after() + Hk::zz());
    println!("{}", std::process::id() > 0);
}
}

mod p7 {
pub fn main() {
    let _1 = 5; let __FILE__ = 6; let __LINE__ = 7; let __dir__ = 8; let p = 9; let puts = 10; let format = 11; let X = 12; let _X = 13; let r#type = 14; let r#self_ = 15; let raise = 16; let binding = 17; let loop_ = 18; let sprintf = 19; let __method__ = 20; let Integer = 21; let block_given = 22; let nil = 23; let caller = 24; let 変 = 25; let É = 26; let print = 27; let __ENCODING__ = 28; let _2 = 29; let require = 30; let catch = 31; let throw = 32; let rand = 33; let lambda = 34;
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}", _1, __FILE__, __LINE__, __dir__, p, puts, format, X, _X, r#type, r#self_, raise, binding, loop_, sprintf, __method__);
    println!("{} {} {} {} {} {} {} {} {} {} {} {} {}", Integer, block_given, nil, caller, 変, É, print, __ENCODING__, _2, require, catch, throw, rand + lambda);
    println!("{:>5}|{:<5}|{:?}", format, print, p); if p > 5 { let v: Vec<i32> = vec![p, puts]; println!("{:?} {}", v, v[0].pow(2)); }
    let x: Option<i32> = None; println!("{}", x.map(|_1| _1 + 1).unwrap_or(puts)); let c = |_1: i32, _2: i32| _1 - _2; println!("{}", c(5, 3));
    let it = 3; let v: Vec<i32> = vec![1, 2].iter().map(|x| x * it).collect(); println!("{:?}", v);
}
}

mod p1 {
#[allow(non_upper_case_globals)] const zero: i32 = 0;
#[allow(non_camel_case_types)] #[derive(Clone, Copy, PartialEq, Debug)] enum Dir { up, down(i32), left }
use Dir::*;
struct unit_s;
static st: i32 = 4;
fn name(x: i32) -> &'static str { match x { zero => "zero", _ => "other" } }
fn d(x: Dir) -> i32 { match x { up => 1, down(n) => n, left => 3 } }
trait Lv { fn lv(&self) -> &'static str; } impl Lv for i32 { fn lv(&self) -> &'static str { "i32" } } impl Lv for &i32 { fn lv(&self) -> &'static str { "&i32" } }
pub fn main() {
    println!("{} {}", name(0), name(5));
    println!("{} {} {}", d(up), d(down(7)), d(left));
    let v = [&&&5]; for x in v.iter() { let f = |&&y: &&&&i32| Lv::lv(y); println!("{}", f(&&**x)); }
    let up2 = up; println!("{:?}", up2);
    let i8 = 3; println!("{}", i8);
    if let left = Dir::up { println!("no") } else { println!("yes") }
}
}

fn main() {
    p4::main();
    p6::main();
    p7::main();
    p1::main();
}
