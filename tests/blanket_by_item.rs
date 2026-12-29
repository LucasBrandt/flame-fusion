use std::fmt::Debug; #[derive(Debug, Clone, PartialEq)] enum Ei<L, R> { Le(L), Ri(R) } use Ei::*;
trait Pb<L, R> { fn pmb(self) -> (Vec<L>, Vec<R>); } impl<L, R, I: Iterator<Item = Ei<L, R>>> Pb<L, R> for I { fn pmb(self) -> (Vec<L>, Vec<R>) { let (mut l, mut r) = (vec![], vec![]); self.for_each(|e| match e { Le(x) => l.push(x), Ri(x) => r.push(x) }); (l, r) } }
trait Un<A> { fn firsts(self) -> Vec<A>; } impl<A, B, I> Un<A> for I where I: IntoIterator<Item = (A, B)> { fn firsts(self) -> Vec<A> { self.into_iter().map(|x| x.0).collect() } }
fn show<T: Debug>(t: T) { println!("{t:?}"); }
fn main() { let (l, r): (Vec<i32>, Vec<char>) = [Le(1), Ri('a'), Le(2)].into_iter().pmb(); println!("{l:?} {r:?}"); let (a, b) = vec![Le("x"), Ri(2.5)].into_iter().pmb(); show((a, b)); show(vec![(1, 'c')].firsts()); show([("k", 2u8)].into_iter().filter(|x| x.1 > 1).firsts()); }
