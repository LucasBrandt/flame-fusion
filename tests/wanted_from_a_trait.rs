// Default type parameters, <_>::zero() by what is wanted, functions cast to what they are.
use std::marker::PhantomData;
trait Idx: Copy + std::fmt::Debug + PartialEq { fn new(x: usize) -> Self; fn zero() -> Self; } impl Idx for u32 { fn new(x: usize) -> u32 { x as u32 } fn zero() -> u32 { 0 } } impl Idx for u8 { fn new(x: usize) -> u8 { x as u8 } fn zero() -> u8 { 0 } }
mod m { pub trait Other { fn zero() -> Self; } impl Other for f32 { fn zero() -> f32 { 0.5 } } pub fn f() -> f32 { Other::zero() } }
#[derive(Clone, Copy, Debug, PartialEq)] struct Nx<Ix = u32>(Ix); impl<Ix: Idx> Nx<Ix> { fn new(x: usize) -> Self { Nx(Idx::new(x)) } }
struct Gr<N, Ty = (), Ix = u32> { n: Vec<(N, Ix)>, t: PhantomData<Ty> } impl<N, Ty, Ix: Idx> Default for Gr<N, Ty, Ix> { fn default() -> Self { Gr { n: vec![], t: PhantomData } } }
impl<N, Ty, Ix: Idx> Gr<N, Ty, Ix> { fn add(&mut self, n: N) -> Nx<Ix> { self.n.push((n, Ix::new(self.n.len()))); Nx::new(self.n.len() - 1) } fn edges(&self, a: Nx<Ix>) -> Edges<N, Ix> { Edges { g: &self.n, a, k: 0 } } }
struct Edges<'a, N, Ix> { g: &'a [(N, Ix)], a: Nx<Ix>, k: usize } impl<'a, N, Ix: Idx> Iterator for Edges<'a, N, Ix> { type Item = (Nx<Ix>, &'a N); fn next(&mut self) -> Option<Self::Item> { let r = self.g.get(self.k)?; self.k += 1; if Nx(r.1) == self.a { return self.next(); } Some((Nx::new(self.k - 1), &r.0)) } }
fn n(x: u32) -> Nx { Nx::new(x as _) } fn make<Ty>() -> Gr<i32, Ty> { let mut g = Gr::default(); g.add(5); g.add(6); g.add(7); g }
fn proj<I: Idx>((r, row): (usize, &Vec<u8>)) -> Vec<I> { row.iter().enumerate().zip(std::iter::repeat(I::new(r))).map(proj1::<I> as fn(((usize, &u8), I)) -> I).collect() } fn proj1<I: Idx>(((k, v), f): ((usize, &u8), I)) -> I { let _ = (v, f); I::new(k * 2) }
fn d<T: Idx>(n: usize) -> Vec<T> { let mut d = vec![T::new(9); n]; d[0] = <_>::zero(); let z: T = <_>::zero(); d.push(z); d }
macro_rules! edges { ($g:expr, $a:expr) => { match $g { ref gr => match $a { x => gr.edges(x).map(|r| (r.0, *r.1)) } } } }
fn main() { println!("{}", m::f()); let g = make(); let x = n(1); println!("{:?}", edges!(&g, x).collect::<Vec<_>>()); let _: &Gr<i32, u8> = &g; let h = make::<u8>(); println!("{:?}", edges!(&h, n(0)).collect::<Vec<_>>()); println!("{:?}", proj::<u8>((1, &vec![1, 2]))); println!("{:?}", d::<u8>(2)); }
