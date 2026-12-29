// Extending tuples, and how long flat_map over arrays is.
use std::cell::RefCell; use std::collections::*;
struct T<'a>(&'static str, &'a RefCell<Vec<String>>, Vec<i32>);
impl Extend<i32> for T<'_> { fn extend<I: IntoIterator<Item = i32>>(&mut self, i: I) { let v: Vec<i32> = i.into_iter().collect(); self.1.borrow_mut().push(format!("{}{:?}", self.0, v)); self.2.extend(v); } }
fn main() {
    let e = RefCell::new(vec![]); let mut p = (T("l", &e, vec![]), T("r", &e, vec![])); p.extend([(1, 2), (3, 4)]); println!("{:?} {:?} {:?}", e.borrow(), p.0.2, p.1.2);
    let e = RefCell::new(vec![]); let mut p = ((T("l", &e, vec![]), T("r", &e, vec![])), ()); p.extend(std::iter::zip([(1, 2), (3, 4)], [(), ()])); println!("{:?} {:?}", e.borrow(), p.0.0.2);
    let mut q: (Vec<i32>, HashSet<i32>) = Default::default(); q.extend([(1, 2), (3, 2)]); println!("{:?}", q); let mut q: (String, Vec<i32>) = Default::default(); q.extend([('a', 2), ('b', 2)]); println!("{:?}", q);
    let u = (); let c: () = [(), ()].into_iter().collect(); println!("{:?} {:?}", u, c);
    let i = (0..10).flat_map(|i| [i]); println!("{:?} {}", i.size_hint(), i.sum::<i32>()); let mut i = (0..10).flat_map(|_| -> [i32; 0] { [] }); println!("{:?} {:?}", i.size_hint(), i.next());
    let mut i = (0..3).flat_map(|i| [i, i]); i.next(); println!("{:?}", i.size_hint()); let i = [[1, 2], [3, 4]].into_iter().flatten(); println!("{:?}", i.size_hint()); let i = [Some(1), None].into_iter().flatten(); println!("{:?}", i.size_hint()); let i = [vec![1], vec![2]].into_iter().flatten(); println!("{:?}", i.size_hint());
    let a = [[1, 2], [3, 4]]; println!("{:?}", a.iter().flatten().size_hint()); println!("{:?}", a.iter().flat_map(|x| x.iter()).size_hint());
}
