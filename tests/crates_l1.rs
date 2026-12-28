trait Ix: Copy + Ord { fn index(&self) -> usize; fn new(n: usize) -> Self; } impl Ix for u32 { fn index(&self) -> usize { *self as usize } fn new(n: usize) -> Self { n as u32 } }
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord)] struct NI<I = u32>(I); impl<I: Ix> NI<I> { fn index(self) -> usize { self.0.index() } } impl<I: Ix> From<I> for NI<I> { fn from(i: I) -> Self { NI(i) } }
trait IntoEdge<E> { type NodeId; fn into_edge(self) -> (Self::NodeId, Self::NodeId, E); }
impl<I, E> IntoEdge<E> for (I, I) where E: Default { type NodeId = I; fn into_edge(self) -> (I, I, E) { let (s, t) = self; (s, t, E::default()) } }
impl<I, E> IntoEdge<E> for (I, I, E) { type NodeId = I; fn into_edge(self) -> (I, I, E) { self } }
impl<'a, I: Copy, E: Clone> IntoEdge<E> for &'a (I, I, E) { type NodeId = I; fn into_edge(self) -> (I, I, E) { (self.0, self.1, self.2.clone()) } }
impl<'a, I: Copy, E: Default> IntoEdge<E> for &'a (I, I) { type NodeId = I; fn into_edge(self) -> (I, I, E) { (self.0, self.1, E::default()) } }
#[derive(Debug)] struct G<N, E, I = u32> { n: Vec<N>, e: Vec<(NI<I>, NI<I>, E)> }
impl<N, E, I: Ix> G<N, E, I> {
    fn from_edges<T>(it: T) -> Self where T: IntoIterator, T::Item: IntoEdge<E>, <T::Item as IntoEdge<E>>::NodeId: Into<NI<I>>, N: Default { let mut g = G { n: vec![], e: vec![] }; g.extend_with(it); g }
    fn extend_with<T>(&mut self, it: T) where T: IntoIterator, T::Item: IntoEdge<E>, <T::Item as IntoEdge<E>>::NodeId: Into<NI<I>>, N: Default {
        let iter = it.into_iter(); for elt in iter { let (s, t, w) = elt.into_edge(); let (s, t) = (s.into(), t.into()); let nx = std::cmp::max(s, t); while nx.index() >= self.n.len() { self.n.push(N::default()); } self.e.push((s, t, w)); } }
}
fn main() { let g = G::<(), ()>::from_edges(&[(0, 1), (1, 3)]); println!("{:?}", g); let g = G::<i32, _>::from_edges([(0, 1, "w"), (2, 0, "v")]); println!("{:?}", g); let g: G<u8, f32> = G::from_edges(vec![(NI(4), NI(1), 0.5)]); println!("{:?}", g); let g = G::<(), i32>::from_edges(&[(0u32, 1, 7)]); println!("{:?}", g); }
