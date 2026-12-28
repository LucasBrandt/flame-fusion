use std::collections::*;
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct D(i32);
impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } }
fn mk(r: std::ops::Range<i32>) -> Vec<D> { r.map(D).collect() }
fn half(v: Vec<D>) -> impl Iterator<Item = i32> { v.into_iter().map(|d| d.0 * 2) }
fn first(it: &mut dyn Iterator<Item = D>) -> Option<D> { it.next() }
fn take2(it: impl Iterator<Item = D>) -> Vec<D> { it.take(2).collect() }
struct Src { left: Vec<D> }
impl Iterator for Src { type Item = D; fn next(&mut self) -> Option<D> { self.left.pop() } }
fn main() {
    { let v = mk(0..4); for d in v { if d.0 == 2 { print!("brk "); break; } print!("body{} ", d.0); } println!("| for"); }
    { let mut it = mk(0..4).into_iter(); it.next(); print!("a "); let k = it.next(); print!("b "); drop(it); println!("{:?} | partial", k); }
    { let mut h = half(mk(0..4)); print!("{:?} ", h.next()); println!("| half"); } println!();
    { let mut it = mk(0..5).into_iter(); let f = first(&mut it); print!("{:?} ", f); let t = it.by_ref().take(2).collect::<Vec<_>>(); print!("{:?} ", t); drop(t); println!("rest {}", it.len()); } println!();
    { let t = take2(mk(0..4).into_iter()); println!("{:?}", t); } println!();
    println!("{:?}", mk(0..4).into_iter().filter(|d| d.0 % 2 == 0).count());
    println!("{:?}", mk(0..4).into_iter().nth(1)); println!();
    println!("{:?}", mk(0..4).into_iter().skip(1).step_by(2).map(|d| d.0).collect::<Vec<_>>());
    println!("{:?}", mk(0..4).into_iter().last()); println!();
    println!("{:?}", mk(0..4).into_iter().max()); println!();
    println!("{:?}", mk(0..4).into_iter().min_by_key(|d| (d.0 - 2).abs())); println!();
    println!("{:?}", mk(0..4).into_iter().find(|d| d.0 == 1)); println!();
    println!("{:?}", mk(0..4).into_iter().position(|d| d.0 == 1)); println!();
    println!("{:?}", mk(0..4).into_iter().zip(mk(10..12)).map(|(a, b)| a.0 + b.0).sum::<i32>()); println!();
    println!("{:?}", mk(0..3).into_iter().chain(mk(5..7)).rev().take(2).collect::<Vec<_>>()); println!();
    println!("{:?}", mk(0..3).into_iter().fold(0, |a, d| a + d.0)); println!();
    println!("{:?}", mk(0..4).into_iter().reduce(|a, b| if a.0 > b.0 { a } else { b })); println!();
    { let mut p = mk(0..3).into_iter().peekable(); print!("{:?} ", p.peek()); print!("{:?} ", p.next_if(|d| d.0 == 7)); println!("|"); } println!();
    println!("{:?}", mk(0..5).into_iter().take_while(|d| d.0 < 2).map(|d| d.0).collect::<Vec<_>>()); println!();
    println!("{:?}", mk(0..5).into_iter().skip_while(|d| d.0 < 2).collect::<Vec<_>>()); println!();
    { let v = mk(0..2); let c: Vec<D> = v.iter().cycle().take(3).cloned().collect(); println!("{:?}", c); } println!();
    { let r: Result<Vec<D>, i32> = mk(0..4).into_iter().map(|d| if d.0 == 2 { Err(d.0) } else { Ok(d) }).collect(); println!("{:?}", r); } println!();
    { let (a, b): (Vec<D>, Vec<D>) = mk(0..4).into_iter().partition(|d| d.0 > 1); println!("{:?} {:?}", a, b); } println!();
    { let v: Vec<D> = std::iter::repeat(D(1)).take(2).collect(); println!("{:?}", v); } println!();
    { let v: Vec<D> = std::iter::repeat_n(D(1), 2).collect(); println!("{:?}", v); } println!();
    { let mut s = Src { left: mk(0..4) }; s.by_ref().take(1).for_each(drop); println!("left {}", s.left.len()); } println!();
    { let m: HashMap<D, D> = mk(0..2).into_iter().zip(mk(5..7)).collect(); println!("{}", m.len()); } println!();
    { let mut m: BTreeMap<i32, D> = mk(0..3).into_iter().map(|d| (d.0, d)).collect(); print!("ins "); m.insert(1, D(9)); print!("rm "); m.remove(&0); println!("{:?}", m); } println!();
    { let mut v = mk(0..5); print!("drain "); { let mut d = v.drain(1..4); d.next(); print!("x "); } println!("{:?}", v); } println!();
    { let mut v = mk(0..5); v.retain(|d| d.0 % 2 == 0); print!("ret "); v.truncate(2); print!("tr "); v.dedup(); v[0] = D(8); v.clear(); println!("end"); }
    { let x = mk(0..3); let y = x.iter().map(|d| d.clone()).filter(|d| d.0 != 1).collect::<Vec<_>>(); println!("{:?}", y); } println!();
    { let v = vec![Some(D(1)), None, Some(D(3))]; let w: Vec<D> = v.into_iter().flatten().collect(); println!("{:?}", w); } println!();
    { let v = vec![mk(0..2), mk(2..4)]; let mut f = v.into_iter().flatten(); f.next(); print!("n "); f.next_back(); println!("|"); } println!();
    { let v = mk(0..3); let refs: Vec<&D> = v.iter().collect(); println!("{:?}", refs); drop(refs); print!("still "); } println!();
    { let d = D(5); let it = mk(0..2).into_iter().map(move |x| x.0 + d.0); print!("made "); println!("{:?}", it.collect::<Vec<_>>()); } println!();
}
