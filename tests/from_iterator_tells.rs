// What a trait's argument, or a trait with the only function of that name, says about a type.
use std::collections::*;
trait Fl: Copy + std::fmt::Debug { fn zero() -> Self; fn inf() -> Self; } impl Fl for f32 { fn zero() -> f32 { 0. } fn inf() -> f32 { 1. / 0. } } impl Fl for u8 { fn zero() -> u8 { 0 } fn inf() -> u8 { 255 } }
fn dist<T: Fl>(n: usize, x: T) -> Vec<T> { let mut d = vec![<_>::inf(); n]; d[0] = <_>::zero(); d[1] = x; d }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] struct Ix(u32); impl Ix { fn index(&self) -> usize { self.0 as usize } }
trait Gr { type Id: Copy; fn ids(&self) -> Vec<Self::Id>; } struct G; impl Gr for G { type Id = Ix; fn ids(&self) -> Vec<Ix> { vec![Ix(1), Ix(2)] } }
fn paths<C, H: Gr>(g: &H) -> impl Iterator<Item = C> where C: FromIterator<H::Id> { let a = g.ids(); let b = g.ids(); vec![a.into_iter().collect::<C>(), b.into_iter().take(1).collect()].into_iter() }
fn main() { println!("{:?} {:?}", dist(3, 1f32), dist(2, 7u8)); let s: HashSet<Vec<_>> = paths(&G).map(|v: Vec<_>| v.into_iter().map(|i| i.index()).collect()).collect(); println!("{}", s.len());
  let s: Vec<Vec<_>> = paths(&G).map(|v: VecDeque<_>| v.into_iter().map(|i| i.index()).collect()).collect(); println!("{:?}", s); for v in paths::<Vec<_>, _>(&G) { println!("{}", v[0].index()); } let w: Vec<BTreeMap<_, _>> = two().collect(); println!("{:?}", w); }
fn two<C: FromIterator<(u8, char)>>() -> impl Iterator<Item = C> { std::iter::once([(1, 'a')].into_iter().collect()) }
