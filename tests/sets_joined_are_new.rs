// What two sets have in common, and so on, as a new set: its items are clones.
use std::collections::{BTreeSet, HashSet};
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)] struct N(i32);
impl Clone for N { fn clone(&self) -> N { println!("clone {}", self.0); N(self.0) } }
fn main() {
    let a: BTreeSet<String> = ["a", "b"].map(String::from).into(); let b: BTreeSet<String> = ["b", "c"].map(String::from).into();
    let mut out = vec![]; for mut s in &a | &b { s.push('x'); out.push(s); } for mut s in &a & &b { s.push('x'); out.push(s); } for mut s in &a - &b { s.push('x'); out.push(s); } for mut s in &a ^ &b { s.push('x'); out.push(s); }
    println!("{a:?} {b:?} {out:?}");
    let a: HashSet<Vec<i32>> = [vec![1], vec![2]].into(); let b: HashSet<Vec<i32>> = [vec![2], vec![3]].into();
    let mut out = vec![]; for mut s in &a | &b { s.push(7); out.push(s); } for mut s in &a & &b { s.push(7); out.push(s); } for mut s in &a - &b { s.push(7); out.push(s); } for mut s in &a ^ &b { s.push(7); out.push(s); }
    out.sort(); let mut l: Vec<_> = a.into_iter().chain(b).collect(); l.sort(); println!("{l:?} {out:?}");
    let (c, d): (BTreeSet<i32>, BTreeSet<i32>) = ([1].into(), [2].into()); println!("{:?}", std::panic::catch_unwind(|| (&c & &d).range(5..1).count()).is_err());
    let a: HashSet<String> = ["a", "b"].map(String::from).into(); let b: HashSet<String> = ["b", "c"].map(String::from).into();
    let mut out = vec![]; for mut s in &a | &b { s.push('x'); out.push(s); } for mut s in &a & &b { s.push('x'); out.push(s); } for mut s in &a - &b { s.push('x'); out.push(s); } for mut s in &a ^ &b { s.push('x'); out.push(s); }
    out.sort(); let mut l: Vec<_> = a.into_iter().chain(b).collect(); l.sort(); println!("{l:?} {out:?}");
    let a: BTreeSet<N> = [N(1), N(2)].into(); let b: BTreeSet<N> = [N(2), N(3)].into();
    println!("{:?}", &a | &b); println!("{:?}", &a & &b); println!("{:?}", &a - &b); println!("{:?}", &a ^ &b);
}
