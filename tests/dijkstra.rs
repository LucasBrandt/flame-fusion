use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap};
#[derive(Copy, Clone, Eq, PartialEq)]
struct State {
    cost: u32,
    node: usize,
}
impl Ord for State {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .cmp(&self.cost)
            .then_with(|| self.node.cmp(&other.node))
    }
}
impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
type Graph = Vec<Vec<(usize, u32)>>;
fn shortest(g: &Graph, s: usize, t: usize) -> Option<(u32, Vec<usize>)> {
    let mut dist: Vec<_> = (0..g.len()).map(|_| u32::MAX).collect();
    let mut prev: Vec<Option<usize>> = vec![None; g.len()];
    let mut heap = BinaryHeap::new();
    dist[s] = 0;
    heap.push(State { cost: 0, node: s });
    while let Some(State { cost, node }) = heap.pop() {
        if node == t {
            let mut path = vec![t];
            let mut cur = t;
            while let Some(p) = prev[cur] {
                path.push(p);
                cur = p;
            }
            path.reverse();
            return Some((cost, path));
        }
        if cost > dist[node] {
            continue;
        }
        for &(n, w) in &g[node] {
            let next = State {
                cost: cost + w,
                node: n,
            };
            if next.cost < dist[next.node] {
                heap.push(next);
                dist[next.node] = next.cost;
                prev[next.node] = Some(node);
            }
        }
    }
    None
}

fn main() {
    let g: Graph = vec![
        vec![(2, 10), (1, 1)],
        vec![(3, 2)],
        vec![(1, 1), (3, 3), (4, 1)],
        vec![(0, 7), (4, 2)],
        vec![],
    ];
    println!("{:?} {:?}", shortest(&g, 0, 4), shortest(&g, 4, 0));
    let mut inv: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for (i, e) in g.iter().enumerate() {
        for (_, w) in e {
            inv.entry(*w).or_insert_with(Vec::new).push(i);
        }
    }
    println!("{:?}", inv);
}
