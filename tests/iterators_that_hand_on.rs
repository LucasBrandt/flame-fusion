// An iterator that hands everything on to what is inside, behind an `impl Iterator`.
use std::collections::*;
enum Both<L, R> { L(L), R(R) }
macro_rules! both { ($v:expr, $p:pat => $r:expr) => { match $v { Both::L($p) => $r, Both::R($p) => $r } }; }
impl<L: Iterator, R: Iterator<Item = L::Item>> Iterator for Both<L, R> {
    type Item = L::Item;
    fn next(&mut self) -> Option<L::Item> { both!(*self, ref mut i => i.next()) }
    fn fold<A, G: FnMut(A, L::Item) -> A>(self, a: A, f: G) -> A { both!(self, i => i.fold(a, f)) }
    fn collect<B: FromIterator<L::Item>>(self) -> B { both!(self, i => i.collect()) }
    fn any<F: FnMut(L::Item) -> bool>(&mut self, f: F) -> bool { both!(*self, ref mut i => i.any(f)) }
}
struct Loud(u32);
impl Iterator for Loud {
    type Item = u32;
    fn next(&mut self) -> Option<u32> { print!("n"); if self.0 == 0 { None } else { self.0 -= 1; Some(self.0) } }
    fn fold<B, F: FnMut(B, u32) -> B>(self, init: B, mut f: F) -> B { print!("F"); let mut a = init; for i in 0..self.0 { a = f(a, i + 10); } a }
}
fn walk(up: bool) -> impl Iterator<Item = u32> { if up { Both::L(Loud(3)) } else { Both::R(vec![7, 8].into_iter()) } }
fn main() {
    println!("{:?} {:?}", walk(true).collect::<Vec<_>>(), walk(false).collect::<Vec<_>>());
    println!("{:?} {}", walk(true).collect::<BTreeSet<_>>(), walk(true).collect::<HashSet<_>>().contains(&10));
    println!("{} {}", walk(true).any(|x| x == 1), walk(true).sum::<u32>());
    println!("{:?}", walk(true).map(|x| x.to_string()).collect::<String>());
    let mut i = walk(true); println!("{:?} {:?}", i.by_ref().take(1).count(), i.count());
    println!("{:?}", [vec![1], vec![2]].iter().flatten().by_ref().count());
}
