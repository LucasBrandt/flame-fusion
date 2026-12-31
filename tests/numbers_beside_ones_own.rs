// `extend` and `from_iter` with plain numbers, next to impls for the program's own items.
struct M(i64); impl Extend<M> for Vec<i64> { fn extend<I: IntoIterator<Item = M>>(&mut self, i: I) { for m in i { self.push(-m.0) } } } impl FromIterator<M> for Vec<i64> { fn from_iter<I: IntoIterator<Item = M>>(i: I) -> Self { let mut v = vec![0]; v.extend(i); v } }
impl Extend<M> for f64 { fn extend<I: IntoIterator<Item = M>>(&mut self, i: I) { for m in i { *self += m.0 as f64 } } }
fn main() {
    let mut v: Vec<i64> = Vec::from_iter([1, 2]); v.extend([3, 4]); v.extend(&[5]); v.extend([M(6)]); v.extend(vec![7; 2]); v.extend((0..3).map(|x| x * x)); v.extend((0..2).map(M)); v.extend(Some(8)); v.extend(None::<M>); println!("{v:?}");
    let w: Vec<i64> = (0..3).collect(); let x: Vec<i64> = (0..3).map(M).collect(); let y: Vec<i64> = Vec::from_iter(Some(M(4))); let z = (0..2).map(|x| M(x + 1)).collect::<Vec<i64>>(); println!("{w:?} {x:?} {y:?} {z:?}");
    let u = [M(3), M(4)]; println!("{}", u.iter().map(|m| m.0).sum::<i64>()); let mut f = 0.5; f.extend([M(1), M(2)]); println!("{f}");
}
