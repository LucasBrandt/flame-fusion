struct Bag(Vec<i32>);
impl IntoIterator for Bag { type Item = i32; type IntoIter = std::vec::IntoIter<i32>; fn into_iter(self) -> Self::IntoIter { println!("into"); self.0.into_iter() } }
impl<'a> IntoIterator for &'a Bag { type Item = &'a i32; type IntoIter = std::slice::Iter<'a, i32>; fn into_iter(self) -> Self::IntoIter { self.0.iter() } }
impl<'a> IntoIterator for &'a mut Bag { type Item = &'a mut i32; type IntoIter = std::slice::IterMut<'a, i32>; fn into_iter(self) -> Self::IntoIter { self.0.iter_mut() } }
struct Cd(u32);
impl Iterator for Cd { type Item = u32; fn next(&mut self) -> Option<u32> { if self.0 == 0 { None } else { self.0 -= 1; Some(self.0) } } }
struct G { rows: Vec<Vec<i32>> }
fn main() {
    let mut v = vec![Bag(vec![1, 2]), Bag(vec![3])];
    for x in v.iter_mut().flatten() { *x *= 2 }
    println!("{:?}", v.iter().flatten().collect::<Vec<_>>());
    println!("{:?}", v.iter().flat_map(|b| b).rev().collect::<Vec<_>>());
    println!("{:?}", v.iter().flat_map(|b| b.0.iter().map(|x| x + 1)).collect::<Vec<_>>());
    println!("{:?}", v.into_iter().flatten().chain(Bag(vec![9])).zip(Bag(vec![4, 5, 6, 7])).collect::<Vec<_>>());
    println!("{:?}", vec![Cd(3), Cd(2)].into_iter().flatten().collect::<Vec<_>>());
    println!("{:?}", (1..3).flat_map(Cd).collect::<Vec<_>>());
    let mut g = G { rows: vec![vec![1, 2], vec![3, 4]] };
    g.rows.iter_mut().flat_map(|r| r).for_each(|x| *x += 1);
    g.rows.iter_mut().flat_map(|r| r.iter_mut()).for_each(|x| *x += 1);
    for x in g.rows.iter_mut().flatten().skip(1).step_by(2) { *x = 0 }
    for x in g.rows.concat() { print!("{x} ") }
    println!();
    let mut o = [Some(1), None, Some(4)];
    o.iter_mut().flatten().for_each(|x| *x += 1);
    if let Some(Some(x)) = o.last_mut() { *x = 100 }
    println!("{o:?}");
    let mut r: Vec<Result<i32, String>> = vec![Ok(1), Err("e".into())];
    for x in r.iter_mut().flatten() { *x = 7 }
    println!("{r:?} {:?}", r.iter().flatten().sum::<i32>());
    let mut ext = vec![0]; ext.extend(&Bag(vec![1, 2])); ext.extend(Bag(vec![3])); println!("{ext:?}");
    let w = [vec!["a", "b"], vec!["c"]]; println!("{:?} {:?}", w.iter().flatten().map(|s| s.len()).sum::<usize>(), w.into_iter().flatten().last());
    println!("{}", ["ab", "c"].iter().flat_map(|s| s.chars()).rev().collect::<String>());
}
