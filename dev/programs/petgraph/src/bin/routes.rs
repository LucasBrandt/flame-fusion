//! Shortest routes, build order and connected parts of a graph.
use petgraph::algo::{connected_components, dijkstra, has_path_connecting, is_cyclic_directed, min_spanning_tree, toposort};
use petgraph::data::FromElements;
use petgraph::dot::{Config, Dot};
use petgraph::graph::{DiGraph, NodeIndex, UnGraph};
use petgraph::visit::{Bfs, Dfs, EdgeRef};
use std::collections::HashMap;

fn main() {
    let mut map: UnGraph<&str, u32> = UnGraph::new_undirected();
    let names = ["Oslo", "Bergen", "Voss", "Hamar", "Bodo"];
    let at: HashMap<&str, NodeIndex> = names.iter().map(|n| (*n, map.add_node(*n))).collect();
    map.extend_with_edges([
        (at["Oslo"], at["Bergen"], 463),
        (at["Oslo"], at["Voss"], 365),
        (at["Voss"], at["Bergen"], 100),
        (at["Oslo"], at["Hamar"], 126),
    ]);
    let far = dijkstra(&map, at["Bergen"], None, |e| *e.weight());
    let mut far: Vec<_> = far.into_iter().map(|(n, d)| (d, map[n])).collect();
    far.sort();
    println!("{far:?}");
    println!("parts {} path {}", connected_components(&map), has_path_connecting(&map, at["Oslo"], at["Bodo"], None));
    let tree = UnGraph::<_, _>::from_elements(min_spanning_tree(&map));
    println!("tree of {} with {} edges", tree.edge_weights().sum::<u32>(), tree.edge_count());

    let mut build = DiGraph::<&str, ()>::new();
    let [app, lib, core, tests] = ["app", "lib", "core", "tests"].map(|n| build.add_node(n));
    build.extend_with_edges([(core, lib), (lib, app), (app, tests), (core, tests)]);
    match toposort(&build, None) {
        Ok(order) => println!("{:?}", order.iter().map(|n| build[*n]).collect::<Vec<_>>()),
        Err(cycle) => println!("cycle at {}", build[cycle.node_id()]),
    }
    println!("{:?}", Dot::with_config(&build, &[Config::EdgeNoLabel]));
    let mut dfs = Dfs::new(&build, lib);
    while let Some(n) = dfs.next(&build) {
        print!("{} ", build[n]);
    }
    println!();
    let mut bfs = Bfs::new(&build, core);
    while let Some(n) = bfs.next(&build) {
        print!("{} ", build[n]);
    }
    println!();
    build.add_edge(tests, core, ());
    println!("cyclic {} {:?}", is_cyclic_directed(&build), toposort(&build, None).is_err());
    for e in build.edges(core) {
        println!("{} -> {}", build[e.source()], build[e.target()]);
    }
}
