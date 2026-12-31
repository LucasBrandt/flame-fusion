// `Bound::clone(&x)` and the like.
use std::{borrow::Cow, cell::*, cmp::Reverse, collections::*, mem::ManuallyDrop, ops::*, rc::Rc, task::Poll};
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct V(i32);
impl Clone for V {
    fn clone(&self) -> V {
        print!("c{} ", self.0);
        V(self.0 + 100)
    }
}
fn main() {
    println!("{:?}", Reverse::clone(&Reverse(V(1))));
    println!("{:?}", Option::clone(&Some(V(2))));
    println!("{:?}", Bound::clone(&Bound::Included(V(3))));
    println!("{:?}", Range::clone(&(V(4)..V(5))));
    println!("{:?}", RangeInclusive::clone(&(V(4)..=V(5))));
    println!("{:?}", RangeFrom::clone(&(V(4)..)));
    println!("{:?}", RangeTo::clone(&(..V(4))));
    println!("{:?}", Cow::clone(&Cow::<[V]>::Owned(vec![V(6)])));
    println!("{:?}", RefCell::clone(&RefCell::new(V(7))));
    println!("{:?}", OnceCell::clone(&OnceCell::from(V(8))));
    println!("{:?}", Poll::clone(&Poll::Ready(V(9))));
    println!("{:?}", ManuallyDrop::clone(&ManuallyDrop::new(V(10))));
    println!("{:?}", ControlFlow::clone(&ControlFlow::<V, i32>::Break(V(11))));
    println!("{:?}", Result::clone(&Ok::<V, i32>(V(12))));
    println!("{:?}", VecDeque::clone(&VecDeque::from([V(13)])));
    println!("{:?}", LinkedList::clone(&LinkedList::from([V(14)])));
    println!("{:?}", BTreeMap::clone(&BTreeMap::from([(V(15), V(16))])));
    println!("{:?}", HashMap::clone(&HashMap::from([(1, V(16))])));
    println!("{:?}", BTreeSet::clone(&BTreeSet::from([V(17)])));
    println!("{:?}", BinaryHeap::clone(&BinaryHeap::from([V(18)])));
    println!("{:?}", Vec::clone(&vec![V(19)]));
    println!("{:?}", HashSet::clone(&HashSet::from([V(20)])));
    println!("{:?}", Rc::clone(&Rc::new(V(21))));
    println!("{:?}", std::cell::Cell::clone(&Cell::new(1)));
    println!("{:?}", [Some(V(23))].iter().map(Option::clone).collect::<Vec<_>>());
    println!("{:?}", <[V; 1]>::clone(&[V(24)]));
    println!("{:?}", <(V, i32)>::clone(&(V(24), 1)));
}
