// The program's types and constants that are called as something inside a class of std's, in methods of that class.
mod types {
    use std::{
        borrow::Cow,
        cmp::Ordering,
        collections::hash_map::{DefaultHasher, Entry},
        collections::*,
        hash::Hasher,
        ops::{Bound, ControlFlow},
        task::Poll,
    };
    #[derive(Debug)]
    struct Owned(String);
    #[derive(Debug)]
    struct Less(i32);
    #[derive(Debug)]
    struct Node(usize);
    #[derive(Debug)]
    struct Part(u64);
    #[derive(Debug)]
    struct Break(i32);
    #[derive(Debug)]
    struct Ready(i32);
    #[derive(Debug)]
    struct Included(i32);
    #[derive(Debug)]
    struct Top(i32);
    #[derive(Debug)]
    struct Slot(i32);
    #[derive(Debug)]
    struct Parts(i32);
    #[derive(Debug)]
    struct Unit(i32);
    #[derive(Debug)]
    struct Occupied(i32);
    trait F<T> {
        fn f(&self) -> T;
    }
    impl F<Owned> for Cow<'_, str> {
        fn f(&self) -> Owned {
            Owned(self.to_string())
        }
    }
    impl F<Less> for Ordering {
        fn f(&self) -> Less {
            Less(*self as i32)
        }
    }
    impl F<Node> for BTreeSet<i32> {
        fn f(&self) -> Node {
            Node(self.len())
        }
    }
    impl F<Node> for BTreeMap<i32, i32> {
        fn f(&self) -> Node {
            Node(self.len())
        }
    }
    impl F<Break> for ControlFlow<i32> {
        fn f(&self) -> Break {
            Break(self.is_break() as i32)
        }
    }
    impl F<Ready> for Poll<i32> {
        fn f(&self) -> Ready {
            Ready(self.is_ready() as i32)
        }
    }
    impl F<Included> for Bound<i32> {
        fn f(&self) -> Included {
            Included(matches!(self, Bound::Included(3)) as i32)
        }
    }
    impl F<Top> for BinaryHeap<i32> {
        fn f(&self) -> Top {
            Top(*self.peek().unwrap())
        }
    }
    impl F<Slot> for HashMap<i32, i32> {
        fn f(&self) -> Slot {
            Slot(self[&1])
        }
    }
    impl F<Slot> for HashSet<i32> {
        fn f(&self) -> Slot {
            Slot(self.len() as i32)
        }
    }
    impl F<Parts> for std::vec::IntoIter<i32> {
        fn f(&self) -> Parts {
            Parts(self.len() as i32)
        }
    }
    impl F<Occupied> for Entry<'_, i32, i32> {
        fn f(&self) -> Occupied {
            Occupied(*self.key())
        }
    }
    impl F<Unit> for std::iter::Rev<std::vec::IntoIter<i32>> {
        fn f(&self) -> Unit {
            Unit(self.len() as i32)
        }
    }
    impl F<Part> for DefaultHasher {
        fn f(&self) -> Part {
            Part(self.finish())
        }
    }
    pub fn main() {
        let c: Cow<str> = "a".into();
        println!("{:?}", c.f());
        println!("{:?}", Ordering::Greater.f());
        println!("{:?}", BTreeSet::from([1]).f());
        println!("{:?}", BTreeMap::from([(1, 2)]).f());
        println!("{:?}", ControlFlow::<i32>::Break(1).f());
        println!("{:?}", Poll::Ready(1).f());
        println!("{:?}", Bound::Included(3).f());
        println!("{:?}", BinaryHeap::from([1, 2]).f());
        println!("{:?}", HashMap::from([(1, 2)]).f());
        println!("{:?}", HashSet::from([1]).f());
        println!("{:?}", vec![1].into_iter().f());
        println!("{:?}", HashMap::from([(1, 2)]).entry(1).f());
        println!("{:?}", vec![1].into_iter().rev().f());
        println!("{:?}", DefaultHasher::new().f());
    }
}

mod consts {
    use std::{collections::hash_map::DefaultHasher, collections::*, sync::mpsc};
    const DONE: i32 = 1;
    const ENDLESS: i32 = 2;
    const MAX: i32 = 3;
    const DOUBLES: i32 = 4;
    static WIDTH: i32 = 5;
    const FEW: i32 = 6;
    const M: i32 = 7;
    const WORDS: i32 = 8;
    const DEGREES: i32 = 9;
    const CAPACITY: i32 = 10;
    const MIN: i32 = 11;
    static KINDS: i32 = 12;
    trait F {
        fn f(&self) -> i32;
    }
    impl F for std::vec::IntoIter<i32> {
        fn f(&self) -> i32 {
            DONE + ENDLESS
        }
    }
    impl F for f32 {
        fn f(&self) -> i32 {
            MAX + DOUBLES + DEGREES
        }
    }
    impl F for f64 {
        fn f(&self) -> i32 {
            MAX + DOUBLES + DEGREES
        }
    }
    impl F for BTreeSet<i32> {
        fn f(&self) -> i32 {
            FEW + CAPACITY + MIN
        }
    }
    impl F for BTreeMap<i32, i32> {
        fn f(&self) -> i32 {
            FEW + CAPACITY + MIN
        }
    }
    impl F for HashMap<i32, i32> {
        fn f(&self) -> i32 {
            WIDTH
        }
    }
    impl F for HashSet<i32> {
        fn f(&self) -> i32 {
            WIDTH
        }
    }
    impl F for DefaultHasher {
        fn f(&self) -> i32 {
            M + WORDS
        }
    }
    impl F for Box<dyn Fn()> {
        fn f(&self) -> i32 {
            KINDS
        }
    }
    impl F for i32 {
        fn f(&self) -> i32 {
            KINDS + MAX
        }
    }
    impl F for &str {
        fn f(&self) -> i32 {
            KINDS + MAX
        }
    }
    pub fn main() {
        println!("{:?}", vec![1].into_iter().f());
        println!("{:?}", 1f32.f());
        println!("{:?}", 1f64.f());
        println!("{:?}", BTreeSet::from([1]).f());
        println!("{:?}", BTreeMap::from([(1, 2)]).f());
        println!("{:?}", HashMap::from([(1, 2)]).f());
        println!("{:?}", HashSet::from([1]).f());
        println!("{:?}", DefaultHasher::new().f());
        println!("{:?}", (Box::new(|| ()) as Box<dyn Fn()>).f());
        println!("{:?}", 1.f());
        println!("{:?}", "a".f());
    }
}

fn main() {
    types::main();
    consts::main();
}
