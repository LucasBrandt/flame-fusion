trait Ix: Copy + PartialEq { fn index(&self) -> usize; } impl Ix for u32 { fn index(&self) -> usize { *self as usize } }
#[derive(Copy, Clone, Debug, PartialEq)] struct NI<I = u32>(I); impl<I: Ix> NI<I> { fn index(self) -> usize { self.0.index() } }
struct Graph<W, I = u32> { w: Vec<W>, adj: Vec<Vec<NI<I>>> }
trait GBase { type NodeId: Copy + PartialEq; type EdgeId; } trait GRef: Copy + GBase {} trait VMap<N> { fn visit(&mut self, n: N) -> bool; fn seen(&self, n: &N) -> bool; }
trait Visitable: GBase { type Map: VMap<Self::NodeId>; fn vmap(&self) -> Self::Map; }
trait Neigh: GRef { type Ns: Iterator<Item = Self::NodeId>; fn neighbors(self, a: Self::NodeId) -> Self::Ns; }
impl<W, I: Ix> GBase for Graph<W, I> { type NodeId = NI<I>; type EdgeId = (); } impl<'a, G: GBase> GBase for &'a G { type NodeId = G::NodeId; type EdgeId = G::EdgeId; } impl<'a, G: GBase> GRef for &'a G {}
struct Bits(Vec<bool>); impl<I: Ix> VMap<NI<I>> for Bits { fn visit(&mut self, n: NI<I>) -> bool { let o = self.0[n.index()]; self.0[n.index()] = true; !o } fn seen(&self, n: &NI<I>) -> bool { self.0[n.index()] } }
impl<W, I: Ix> Visitable for Graph<W, I> { type Map = Bits; fn vmap(&self) -> Bits { Bits(vec![false; self.w.len()]) } } impl<'a, G: Visitable> Visitable for &'a G { type Map = G::Map; fn vmap(&self) -> Self::Map { (*self).vmap() } }
impl<'a, W, I: Ix> Neigh for &'a Graph<W, I> { type Ns = std::vec::IntoIter<NI<I>>; fn neighbors(self, a: NI<I>) -> Self::Ns { self.adj[a.index()].clone().into_iter() } }
struct Dfs<N, VM> { stack: Vec<N>, d: VM }
impl<N, VM> Dfs<N, VM> where N: Copy + PartialEq, VM: VMap<N> {
    fn new<G>(graph: G, start: N) -> Self where G: GRef + Visitable<NodeId = N, Map = VM> { let mut dfs = Self::empty(graph); dfs.move_to(start); dfs }
    fn empty<G>(graph: G) -> Self where G: GRef + Visitable<NodeId = N, Map = VM> { Dfs { stack: Vec::new(), d: graph.vmap() } }
    fn move_to(&mut self, s: N) { self.stack.clear(); self.stack.push(s); }
    fn next<G>(&mut self, graph: G) -> Option<N> where G: Neigh<NodeId = N> { while let Some(n) = self.stack.pop() { if self.d.visit(n) { for s in graph.neighbors(n) { if !self.d.seen(&s) { self.stack.push(s); } } return Some(n); } } None }
}
fn main() { let g = Graph { w: vec!["a", "b", "c"], adj: vec![vec![NI(1u32), NI(2)], vec![NI(2)], vec![]] }; let mut d = Dfs::new(&g, NI(0)); while let Some(n) = d.next(&g) { println!("{} {}", n.index(), g.w[n.index()]); } let e = Dfs::empty(&g); println!("{}", e.stack.len() + e.d.0.len()); }
