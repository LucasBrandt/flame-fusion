// from_iter of std's collections, called by name.
use std::collections::*; use std::iter::FromIterator;
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)] struct Mine; impl FromIterator<u8> for Mine { fn from_iter<I: IntoIterator<Item = u8>>(_: I) -> Self { Mine } }
fn main() { let v = vec![(("A", "B"), 2)]; let c = HashMap::<(&str, &str), i32>::from_iter(v.clone()); println!("{}", c[&("A", "B")]); println!("{:?}", BTreeMap::<_, i32>::from_iter(v)); let a: BTreeSet<i32> = BTreeSet::from_iter([3, 1]); println!("{:?} {:?}", a, VecDeque::from_iter([1u8, 2].iter())); let h = BinaryHeap::from_iter(vec![1, 5]); println!("{:?} {:?}", h.peek(), Mine::from_iter(vec![])); println!("{:?}", LinkedList::from_iter("ab".chars())); }
