// Lists of () can be longer than anything Ruby has room for.
use std::cmp::Ordering;

fn main() {
    let a = [(); usize::MAX];
    println!("{} {}", a.len(), a.is_empty());
    let v: &[()] = &a;
    println!("{} {}", v.windows(2).count(), v.array_windows::<1>().count());
    println!("{:?} {:?}", v.binary_search(&()), v.binary_search_by(|_| Ordering::Less));
    println!("{} {:?}", v.chunks(3).len(), v.chunks(16).nth_back(0).map(|c| c.len()));
    println!("{} {}", v[5..].len(), v[..=9].len());
    println!("{:?} {:?}", v.iter().size_hint(), v.iter().len());
    println!("{:?} {:?} {:?}", v.get(usize::MAX), v.get(usize::MAX - 1), v.get(3..5));
    println!("{:?} {:?}", v.first(), v.last());
    let (l, r) = v.split_at(7);
    println!("{} {}", l.len(), r.len());
    let mut rest = v;
    println!("{:?} {}", rest.split_off(..usize::MAX - 2).map(|s| s.len()), rest.len());
    println!("{:?} {:?}", rest.split_off(..=usize::MAX), rest);
    println!("{:?}", v.split_first().map(|(x, s)| (*x, s.len())));
    let mut w = vec![(); usize::MAX - 1];
    w.push(());
    println!("{} {:?} {}", w.len(), w.pop(), w.len());
}
