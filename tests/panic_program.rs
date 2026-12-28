#![allow(arithmetic_overflow, unconditional_panic)]
// Panics in the middle of ordinary code: each has to name its own line and column.
use std::panic::catch_unwind;
use std::fmt;
use std::collections::HashMap;
fn t(n: &str, f: fn()) { eprintln!("{n}"); let _ = catch_unwind(f); }
struct G<T>(Vec<T>);
impl<T: Copy + fmt::Debug> G<T> {
    fn at(&self, i: usize) -> T { self.0[i] }
    fn first(&self) -> T { *self.0.first().expect("empty G") }
    #[track_caller] fn need(&self, n: usize) -> &Self { assert!(self.0.len() >= n, "need {n}"); self }
}
impl<T> Iterator for G<T> { type Item = T; fn next(&mut self) -> Option<T> { if self.0.len() == 1 { panic!("last one") } self.0.pop() } }
struct Shown(i32);
impl fmt::Display for Shown { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { write!(f, "{}", 10 / self.0) } }
impl PartialEq for Shown { fn eq(&self, o: &Shown) -> bool { self.0 / o.0 == 1 } }
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)] enum Tok { Num(i64), Op(char) }
fn parse(s: &str) -> Vec<Tok> {
    let cs: Vec<char> = s.chars().collect();
    let mut i = 0; let mut out = vec![];
    while i < cs.len() {
        match cs[i] {
            c @ '0'..='9' => { let mut n = c.to_digit(10).unwrap() as i64; while cs[i + 1].is_ascii_digit() { i += 1; n = n * 10 + cs[i].to_digit(10).unwrap() as i64; } out.push(Tok::Num(n)); }
            c if "+-".contains(c) => out.push(Tok::Op(c)),
            other => unreachable!("bad {:?} at {}", other, i),
        }
        i += 1;
    }
    out
}
fn rec(n: u32, v: &mut Vec<u32>) { if n == 0 { v[7] = 1; } else { v.push(n); rec(n - 1, v); v.pop().unwrap(); } }
mod deep { pub mod er { pub const K: usize = 3; pub fn pick<const N: usize>(a: [u8; N]) -> u8 { a[super::er::K + N - 3] } } }
fn main() {
    t("g.at", || { G(vec![1, 2]).at(5); });
    t("g.first", || { G::<u8>(vec![]).first(); });
    t("g.need", || { G(vec![1]).need(1).need(3); });
    t("iter", || { for x in G(vec![1, 2, 3]) { eprintln!("x{x}"); } });
    t("iter collect", || { let v: Vec<i32> = G(vec![1, 2, 3]).map(|x| x * 2).collect(); drop(v); });
    t("shown", || println!("{}", Shown(0)));
    t("shown str", || { let _ = Shown(0).to_string(); });
    t("eq", || { let _ = Shown(1) == Shown(0); });
    t("assert eq user", || assert_eq!(1u8 + Shown(5).0 as u8, 250u8 + 3));
    t("parse", || { parse("12+3"); });
    t("parse2", || { parse("+x"); });
    t("rec", || rec(3, &mut vec![]));
    t("const generic", || { deep::er::pick([1, 2, 3]); });
    t("map index", || { let m: HashMap<&str, Vec<i32>> = HashMap::from([("a", vec![1])]); println!("{}", m["a"][0] + m["a"][1]); });
    t("map index2", || { let m: HashMap<&str, i32> = HashMap::new(); println!("{}", m["zz"]); });
    t("string idx", || { let s = "hello"; let w: Vec<&str> = s.split('l').collect(); println!("{}", w[1].len() + w[3].len()); });
    t("slice pat", || { let v = [1, 2, 3]; let [a, .., b] = v; let d = a - 1; println!("{}", b / d); });
    t("let else", || { let Some(x) = None::<i32> else { panic!("no x") }; drop(x); });
    t("while let", || { let mut st = vec![1u32, 0]; while let Some(x) = st.pop() { println!("{}", 5 - 6 * x); } });
    t("nested idx", || { let g = vec![vec![0usize, 9], vec![1]]; let i = 1; println!("{}", g[g[0][i]][0]); });
    t("compound idx", || { let mut g = vec![vec![250u8; 2]; 2]; g[1][1] += 3; g[1][1] += 3; });
    t("shift amt", || { let n = "abc".len() as u32 * 11; println!("{}", 1u32 << n); });
    t("chars nth", || { println!("{}", "abc".chars().nth(5).unwrap()); });
    t("block expr", || { let x = { let y = 3u8; y - { let z = 4u8; z } }; println!("{x}"); });
    t("if cond", || { let v: Vec<u8> = vec![]; if v[0] > 1 && v[1] > 2 { println!("no"); } });
    t("closure fnmut", || { let mut c = 0u8; let mut inc = || { c -= 1; c }; inc(); });
    t("sort cmp", || { let mut v = vec![3, 1, 2]; v.sort_by(|a, b| if *a == 1 { panic!("cmp {a}") } else { a.cmp(b) }); });
    t("sum overflow by hand", || { let v = [200u8, 100]; let mut s = 0; for x in v.iter() { s += x; } println!("{s}"); });
    t("mutex", || { let m = std::sync::Mutex::new(vec![1]); m.lock().unwrap()[3] = 1; });
    t("boxed err", || { let r: Result<(), Box<dyn std::error::Error>> = Err("boxed".into()); r.unwrap(); });
    t("expect fmt", || { "12a".parse::<u32>().expect(&format!("bad {}", 3)); });
    t("multi", || { let _x = Some(3)
        .map(|v| v + 1)
        .filter(|v| *v > 10)
        .unwrap(); });
    t("args eval", || { fn two(a: i32, b: i32) -> i32 { a + b } two(1, None.unwrap_or(2)); two("1".parse().unwrap(), "x".parse().unwrap()); });
}
