//! SmallVec as a struct field: polygons, adjacency lists and path building.
use smallvec::{SmallVec, SmallVecError};
use std::collections::{BTreeMap, HashSet, VecDeque};
use std::fmt;
use std::io::Write as _;

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Path(SmallVec<u16, 6>);
impl fmt::Display for Path {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, n) in self.0.iter().enumerate() {
            write!(f, "{}{n}", if i == 0 { "" } else { "→" })?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone)]
struct Polygon {
    name: String,
    points: SmallVec<(f64, f64), 4>,
}
impl Polygon {
    fn new(name: &str, points: impl IntoIterator<Item = (f64, f64)>) -> Self {
        Polygon { name: name.to_string(), points: points.into_iter().collect() }
    }
    fn edges(&self) -> impl Iterator<Item = ((f64, f64), (f64, f64))> + '_ {
        let next = self.points.iter().cycle().skip(1);
        self.points.iter().copied().zip(next.copied())
    }
    fn area(&self) -> f64 {
        self.edges().map(|((x1, y1), (x2, y2))| x1 * y2 - x2 * y1).sum::<f64>() / 2.0
    }
    /// Keep the part with x <= limit (Sutherland-Hodgman against one line).
    fn clip_x(&self, limit: f64) -> Polygon {
        let mut out = SmallVec::new();
        for (a, b) in self.edges() {
            if a.0 <= limit {
                out.push(a);
            }
            if (a.0 <= limit) != (b.0 <= limit) {
                let t = (limit - a.0) / (b.0 - a.0);
                out.push((limit, a.1 + t * (b.1 - a.1)));
            }
        }
        Polygon { name: format!("{}|x<={limit}", self.name), points: out }
    }
}

fn shortest(graph: &BTreeMap<u16, SmallVec<u16, 4>>, from: u16, to: u16) -> Option<Path> {
    let mut queue = VecDeque::from([Path(SmallVec::from([from]))]);
    let mut seen = HashSet::from([from]);
    while let Some(path) = queue.pop_front() {
        let last = *path.0.last()?;
        if last == to {
            return Some(path);
        }
        for &n in graph.get(&last)? {
            if seen.insert(n) {
                let mut next = path.clone();
                next.0.push(n);
                queue.push_back(next);
            }
        }
    }
    None
}

fn main() -> Result<(), SmallVecError> {
    let shapes = [
        Polygon::new("triangle", [(0.0, 0.0), (4.0, 0.0), (0.0, 3.0)]),
        Polygon::new("square", [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]),
        Polygon::new("hexagon", (0..6).map(|i| (i as f64 * std::f64::consts::FRAC_PI_3).sin_cos()).map(|(y, x)| (x, y))),
    ];
    for s in &shapes {
        let cut = s.clip_x(0.75);
        println!("{:<9} n={} heap={:<5} area={:.4}", s.name, s.points.len(), s.points.spilled(), s.area());
        println!("  {} n={} heap={} area={:.4}", cut.name, cut.points.len(), cut.points.spilled(), cut.area());
        println!("  {:.2?}", cut.points);
    }
    let mut graph: BTreeMap<u16, SmallVec<u16, 4>> = BTreeMap::new();
    for i in 1..=12u16 {
        for j in (2 * i..=12).step_by(i as usize) {
            graph.entry(i).or_default().push(j);
            graph.entry(j).or_default().insert(0, i);
        }
    }
    for (n, adj) in &graph {
        println!("{n:>2}: {}{:?}", if adj.spilled() { "*" } else { " " }, adj);
    }
    for (a, b) in [(7, 11), (8, 12), (5, 5), (5, 99)] {
        println!("{a} to {b}: {}", shortest(&graph, a, b).map_or("unreachable".into(), |p| p.to_string()));
    }

    // Byte buffers implement io::Write.
    let mut buf: SmallVec<u8, 16> = SmallVec::new();
    write!(buf, "{:04}", 42).unwrap();
    println!("{:?} spilled={}", std::str::from_utf8(&buf), buf.spilled());
    writeln!(buf, " and a longer tail").unwrap();
    println!("{:?} spilled={}", String::from_utf8_lossy(&buf), buf.spilled());

    let mut huge: SmallVec<u64, 2> = SmallVec::from([1, 2]);
    huge.try_reserve(10)?;
    println!("reserved, spilled={}", huge.spilled());
    let outcome = huge.try_reserve(usize::MAX);
    println!("{:?}, contents still {huge:?}", outcome);
    huge.try_grow(usize::MAX / 4)?;
    println!("not printed");
    Ok(())
}
