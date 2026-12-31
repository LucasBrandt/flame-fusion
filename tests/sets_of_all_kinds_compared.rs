// Each pair of the subsets of 0..5, once with an order of their own: what is_subset and the others say, and how often they ask.
use std::cell::Cell;
use std::cmp::Ordering;
use std::collections::{BTreeSet, HashSet};

thread_local!(static ASKED: Cell<u64> = Cell::new(0));

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct K(i32);
impl PartialOrd for K {
    fn partial_cmp(&self, o: &K) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for K {
    fn cmp(&self, o: &K) -> Ordering {
        ASKED.set(ASKED.get() + 1);
        o.0.cmp(&self.0)
    }
}

fn members(bits: u32) -> impl Iterator<Item = i32> {
    (0..5).filter(move |i| bits >> i & 1 == 1)
}

fn main() {
    let mut sums = [0u64; 8];
    for a in 0..32 {
        for b in 0..32 {
            let (x, y): (BTreeSet<K>, BTreeSet<K>) = (members(a).map(K).collect(), members(b).map(K).collect());
            let (p, q): (BTreeSet<i32>, BTreeSet<i32>) = (members(a).collect(), members(b).collect());
            let (h, i): (HashSet<K>, HashSet<K>) = (members(a).map(K).collect(), members(b).map(K).collect());
            let sub = a & b == a;
            assert_eq!([x.is_subset(&y), y.is_superset(&x), p.is_subset(&q), h.is_subset(&i)], [sub; 4], "{a} {b}");
            assert_eq!([x.is_disjoint(&y), p.is_disjoint(&q), h.is_disjoint(&i)], [a & b == 0; 3], "{a} {b}");
            let count = |n: u32| n.count_ones() as usize;
            let mut asked = |n: usize, f: &dyn Fn() -> usize, right: usize| {
                ASKED.set(0);
                assert_eq!(f(), right, "{a} {b} {n}");
                sums[n] += ASKED.get();
            };
            asked(0, &|| x.is_subset(&y) as usize, sub as usize);
            asked(1, &|| x.union(&y).count(), count(a | b));
            asked(2, &|| x.intersection(&y).count(), count(a & b));
            asked(3, &|| x.difference(&y).count(), count(a & !b));
            asked(4, &|| x.symmetric_difference(&y).count(), count(a ^ b));
            asked(5, &|| x.is_disjoint(&y) as usize, (a & b == 0) as usize);
            asked(6, &|| (&x | &y).len() + (&x & &y).len(), count(a | b) + count(a & b));
            asked(7, &|| (&x - &y).len() + (&x ^ &y).len(), count(a & !b) + count(a ^ b));
        }
    }
    println!("{sums:?}");
}
