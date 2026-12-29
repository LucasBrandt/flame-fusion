// Which trait a <_>:: means, and items of which only the shape is known.
mod a { pub trait Fm: Copy { fn zero() -> Self; fn inf() -> Self; } impl Fm for f64 { fn zero() -> f64 { 0. } fn inf() -> f64 { 1. / 0. } } } mod b { pub trait Zz { fn zero() -> Self; } impl Zz for u8 { fn zero() -> u8 { 1 } } pub fn f() -> u8 { Zz::zero() } }
trait Ed { type W: a::Fm; fn w(&self) -> Self::W; } struct E; impl Ed for E { type W = f64; fn w(&self) -> f64 { 2.5 } }
use a::Fm; fn go<G: Ed>(g: G, s: usize) -> Vec<G::W> { let mut d = vec![<_>::inf(); 3]; let ix = |i| i; d[ix(s)] = <_>::zero(); for _ in 0..1 { d[2] = g.w(); } d }
fn main() { println!("{:?} {}", go(E, 1), b::f()); two(); }
#[derive(Clone, Debug)] enum El<N, E> { Node { w: N }, Edge { w: E } }
trait Ei<N, E>: Iterator<Item = El<N, E>> { fn fe<F>(self, f: F) -> Fe<Self, F> where Self: Sized, F: FnMut(El<&mut N, &mut E>) -> bool { Fe { i: self, f } } } impl<N, E, I: ?Sized> Ei<N, E> for I where I: Iterator<Item = El<N, E>> {}
struct Fe<I, F> { i: I, f: F } impl<I, F, N, E> Iterator for Fe<I, F> where I: Iterator<Item = El<N, E>>, F: FnMut(El<&mut N, &mut E>) -> bool { type Item = El<N, E>; fn next(&mut self) -> Option<Self::Item> { loop { let mut e = self.i.next()?; let k = (self.f)(match e { El::Node { ref mut w } => El::Node { w }, El::Edge { ref mut w } => El::Edge { w } }); if k { return Some(e); } } } }
fn two() { use El::*; let l = [Node { w: "A" }, Node { w: "B" }, Edge { w: 7 }]; println!("{:?}", l.iter().cloned().fe(|e| match e { Node { ref w } if **w == "B" => false, _ => true }).collect::<Vec<_>>()); }
