// A loop over a collection whose type is only told after it.
use std::collections::BTreeSet; #[derive(Debug)] struct Grid { w: usize, h: usize, v: BTreeSet<(usize, usize)> }
impl FromIterator<(usize, usize)> for Grid { fn from_iter<T>(iter: T) -> Self where T: IntoIterator<Item = (usize, usize)> { let v = iter.into_iter().collect(); let mut w = 0; let mut h = 0; for &(x, y) in &v { if x + 1 > w { w = x + 1; } if y + 1 > h { h = y + 1; } } Grid { w, h, v } } }
fn main() { println!("{:?}", vec![(1, 2), (3, 1)].into_iter().collect::<Grid>()); }
