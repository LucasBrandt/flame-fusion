// Options that are looked at right where they are made, which Ruby does without.
use std::collections::*;
#[derive(Debug, Clone, Copy, PartialEq)] struct P { a: i32 }
fn q(v: &mut Vec<i32>, m: &HashMap<String, i32>, k: &str) -> Option<i32> {
    let a = v.pop()?;
    let b = *m.get(k)?;
    let c = v.get(1).copied()?;
    let d = a.checked_add(b)?;
    let e = v.first()?;
    Some(a + b + c + d + e)
}
fn main() {
    let mut v = vec![3, 1, 2, 5, 5, 6];
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert("a".to_string(), 4);
    println!("{:?}", q(&mut v, &m, "a"));
    while let Some(x) = v.pop() { print!("{x} "); }
    if let Some(x) = m.get("a") { println!("{x}"); }
    if let Some(x) = m.get_mut("a") { *x += 1; }
    match m.get("b") { Some(x) => println!("{x}"), None => println!("none") }
    let mut dq = VecDeque::from([1, 2, 3]);
    while let Some(x) = dq.pop_front() { print!("{x} "); }
    let ps = vec![P { a: 1 }, P { a: 2 }];
    let x = ps.get(0).unwrap().a + ps.get(7).map(|p| p.a).unwrap_or(3) + ps.last().map_or(0, |p| p.a);
    println!("{x} {}", ps.get(1).is_some());
    let mut it = ps.iter();
    while let Some(p) = it.next() { print!("{p:?}"); }
    let mut cs = "a1b".chars();
    while let Some(c) = cs.next() { if let Some(d) = c.to_digit(10) { print!("{d}"); } }
    let s = "k=v";
    if let Some((a, b)) = s.split_once('=') { println!("{a}{b}"); }
    if let Some(i) = s.find('=') { println!("{i}"); }
    let mut heap = BinaryHeap::from([1, 5, 2]);
    while let Some(x) = heap.pop() { print!("{x}"); }
    let Some(z) = ps.get(1) else { return };
    println!("{z:?}");
    let mut pk = [1, 2, 3].iter().peekable();
    while let Some(&n) = pk.peek() { print!("{n}"); pk.next(); }
}
