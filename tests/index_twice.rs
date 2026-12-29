// Two Index impls, and an output that depends on which.
use std::ops::{Index, IndexMut};
#[derive(Clone, Copy)] struct N(usize); #[derive(Clone, Copy)] struct E(usize); struct G<A, B> { a: Vec<A>, b: Vec<B> }
impl<A, B> Index<N> for G<A, B> { type Output = A; fn index(&self, i: N) -> &A { &self.a[i.0] } } impl<A, B> IndexMut<N> for G<A, B> { fn index_mut(&mut self, i: N) -> &mut A { &mut self.a[i.0] } }
impl<A, B> Index<E> for G<A, B> { type Output = B; fn index(&self, i: E) -> &B { &self.b[i.0] } } impl<A, B> IndexMut<E> for G<A, B> { fn index_mut(&mut self, i: E) -> &mut B { &mut self.b[i.0] } }
trait Gi { fn index(&self) -> usize; const IS_NODE: bool; } impl Gi for N { fn index(&self) -> usize { self.0 } const IS_NODE: bool = true; } impl Gi for E { fn index(&self) -> usize { self.0 } const IS_NODE: bool = false; }
impl<A, B> G<A, B> { fn twice<T, U>(&mut self, i: T, j: U) -> (&mut <Self as Index<T>>::Output, &mut <Self as Index<U>>::Output) where Self: IndexMut<T> + IndexMut<U>, T: Gi, U: Gi {
  assert!(T::IS_NODE != U::IS_NODE || i.index() != j.index()); unsafe { let s = self as *mut _; (<Self as IndexMut<T>>::index_mut(&mut *s, i), <Self as IndexMut<U>>::index_mut(&mut *s, j)) } } }
fn main() { let mut g = G { a: vec![1., 2.], b: vec![10., 20.] }; let (x, y) = g.twice(N(0), E(1)); *x += *y; *y = 5.; println!("{:?} {:?}", g.a, g.b);
  let (x, y) = g.twice(N(0), N(1)); std::mem::swap(x, y); println!("{:?}", g.a); }
