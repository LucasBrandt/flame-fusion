use std::ops::Index;
struct Lazy<I: Iterator> { it: I, buffer: Vec<I::Item> }
impl<I, J> Index<J> for Lazy<I> where I: Iterator, I::Item: Sized, Vec<I::Item>: Index<J> { type Output = <Vec<I::Item> as Index<J>>::Output; fn index(&self, j: J) -> &Self::Output { self.buffer.index(j) } }
impl<I: Iterator> Lazy<I> { fn next(&mut self) -> bool { if let Some(x) = self.it.next() { self.buffer.push(x); true } else { false } } fn at(&self, ix: &[usize]) -> Vec<I::Item> where I::Item: Clone { ix.iter().map(|i| self.buffer[*i].clone()).collect() } }
#[derive(Clone, Copy)] struct Raw([u32; 4]); #[derive(Clone, Copy)] struct Raw2([Raw; 2]);
trait Store<S> { unsafe fn unpack(p: S) -> Self; } trait Multi<L> { fn lanes(self) -> L; fn from(l: L) -> Self; }
#[derive(Clone, Copy, Debug)] struct U4([u32; 4]); #[derive(Clone, Copy, Debug)] struct U2([u64; 2]); #[derive(Clone, Copy, Debug)] struct X2<W, G>([W; 2], std::marker::PhantomData<G>); #[derive(Clone, Copy, Debug)] struct G0;
impl Store<Raw> for U4 { unsafe fn unpack(p: Raw) -> Self { U4(p.0) } } impl Store<Raw> for U2 { unsafe fn unpack(p: Raw) -> Self { U2([p.0[0] as u64, p.0[1] as u64]) } } impl<W: Copy + Store<Raw>, G> Store<Raw2> for X2<W, G> { unsafe fn unpack(p: Raw2) -> Self { X2([W::unpack(p.0[0]), W::unpack(p.0[1])], std::marker::PhantomData) } }
impl Multi<[u32; 4]> for U4 { fn lanes(self) -> [u32; 4] { self.0 } fn from(l: [u32; 4]) -> Self { U4(l) } } impl<W: Copy, G> Multi<[W; 2]> for X2<W, G> { fn lanes(self) -> [W; 2] { self.0 } fn from(l: [W; 2]) -> Self { X2(l, std::marker::PhantomData) } }
trait Mach: Copy { type A: Store<Raw> + Multi<[u32; 4]> + Copy + std::fmt::Debug; type B: Store<Raw2> + Multi<[Self::A; 2]> + Copy + std::fmt::Debug; fn unpack<S, V: Store<S>>(self, s: S) -> V { unsafe { V::unpack(s) } } fn vec<V, A>(self, a: A) -> V where V: Multi<A> { V::from(a) } }
#[derive(Copy, Clone)] struct Gen; impl Mach for Gen { type A = U4; type B = X2<U4, G0>; }
fn go<M: Mach>(m: M) { let a: M::A = m.unpack(Raw([1, 2, 3, 4])); let b: M::B = m.unpack(Raw2([Raw([5; 4]), Raw([6; 4])])); let c: M::A = m.vec([7, 8, 9, 0]); let d: M::B = m.vec([a, c]); println!("{:?} {:?} {:?} {:?}", a, b, c, a.lanes()[3]); }
fn main() { let mut l = Lazy { it: 0..3, buffer: vec![] }; while l.next() {} println!("{} {:?} {:?}", l[1], &l[1..], l.at(&[2, 0])); go(Gen); }
