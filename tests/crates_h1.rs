use std::marker::PhantomData;
struct D; struct U; trait Dir { fn d() -> bool; } impl Dir for D { fn d() -> bool { true } } impl Dir for U { fn d() -> bool { false } }
trait Ix: Copy { fn new(n: usize) -> Self; fn index(&self) -> usize; fn name() -> &'static str; } impl Ix for u32 { fn new(n: usize) -> Self { n as u32 } fn index(&self) -> usize { *self as usize } fn name() -> &'static str { "u32" } } impl Ix for u8 { fn new(n: usize) -> Self { n as u8 } fn index(&self) -> usize { *self as usize } fn name() -> &'static str { "u8" } }
#[derive(Copy, Clone, Debug, PartialEq)] struct N<I = u32>(I); impl<I: Ix> N<I> { fn new(n: usize) -> Self { N(I::new(n)) } fn index(self) -> usize { self.0.index() } } impl<I: Ix> From<I> for N<I> { fn from(i: I) -> Self { N(i) } }
struct G<W, T = D, I = u32> { w: Vec<W>, e: Vec<(I, I)>, p: PhantomData<T> }
impl<W> G<W, D> { fn new() -> Self { G { w: vec![], e: vec![], p: PhantomData } } } impl<W> G<W, U> { fn new_un() -> Self { G { w: vec![], e: vec![], p: PhantomData } } }
impl<W, T: Dir, I: Ix> G<W, T, I> { fn cap(n: usize) -> Self { G { w: Vec::with_capacity(n), e: vec![], p: PhantomData } } fn add(&mut self, w: W) -> N<I> { self.w.push(w); N::new(self.w.len() - 1) } fn edge(&mut self, a: N<I>, b: N<I>) { self.e.push((a.0, b.0)); } fn max<A: Into<N<I>>>(&self, a: A, b: A) -> usize { let (a, b) = (a.into(), b.into()); a.index().max(b.index()) } fn d(&self) -> (bool, &'static str) { (T::d(), I::name()) } }
type Un<W, I = u32> = G<W, U, I>;
fn main() {
    let mut g = G::new(); let a = g.add("a"); let b = g.add("b"); g.edge(a, b); println!("{:?} {:?} {}", g.d(), g.e, g.max(a, b)); println!("{}", g.max(0, 1));
    let mut u = G::new_un(); let x = u.add(1); println!("{:?} {:?}", u.d(), x); let mut c = G::<i32, U, u8>::cap(3); c.add(5); println!("{:?} {}", c.d(), c.w.len()); let t = Un::<i32>::cap(1); println!("{:?}", t.d()); let mut s: Un<char, u8> = Un::cap(1); let n = s.add('c'); println!("{:?} {:?}", s.d(), n);
}
