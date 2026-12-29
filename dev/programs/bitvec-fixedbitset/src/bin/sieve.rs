//! Prime sieve, sets of days and an iterator that is one of two things.
use bit_vec::BitVec;
use either::{for_both, Either, Left, Right};
use fixedbitset::FixedBitSet;

fn sieve(n: usize) -> FixedBitSet {
    let mut set = FixedBitSet::with_capacity(n + 1);
    set.insert_range(2..);
    let mut i = 2;
    while i * i <= n {
        if set.contains(i) {
            for j in (i * i..=n).step_by(i) {
                set.set(j, false);
            }
        }
        i += 1;
    }
    set
}
fn walk(n: i32, down: bool) -> impl Iterator<Item = i32> {
    if down { Left((0..n).rev()) } else { Right(0..n) }
}

fn main() {
    let primes = sieve(60);
    println!("{:?}", primes.ones().collect::<Vec<_>>());
    println!("{} {:?} {:?}", primes.count_ones(..), primes.minimum(), primes.maximum());
    let mut work: FixedBitSet = [0, 1, 2, 3, 4].into_iter().collect();
    let gym: FixedBitSet = [1, 3, 6].into_iter().collect();
    println!("{:?} {:?}", work.intersection(&gym).collect::<Vec<_>>(), work.difference(&gym).collect::<Vec<_>>());
    work.grow(8);
    work.union_with(&gym);
    println!("{work} {} {}", work.is_superset(&gym), work.is_disjoint(&gym));
    work.toggle_range(..);
    println!("{:?}", work.ones().collect::<Vec<_>>());

    let mut bv = BitVec::from_elem(10, false);
    bv.set(3, true);
    bv.set(9, true);
    println!("{bv:?} {:?}", bv.to_bytes());
    bv.negate();
    println!("{:?} {} {}", bv.iter().filter(|b| *b).count(), bv.any(), bv.all());
    println!("{:?}", BitVec::from_bytes(&[0b1010_0000]).iter().take(4).collect::<Vec<_>>());

    println!("{:?} {:?}", walk(4, true).collect::<Vec<_>>(), walk(4, false).sum::<i32>());
    let e: Either<String, i32> = if primes.contains(7) { Left("seven".into()) } else { Right(7) };
    println!("{} {:?} {:?}", e, e.as_ref().left(), e.as_ref().map_left(|s| s.len()).flip());
    println!("{}", for_both!(e, v => v.to_string()));
    let (l, r): (Vec<i32>, Vec<char>) = [Left(1), Right('a'), Left(2)].into_iter().partition_map_both();
    println!("{l:?} {r:?}");
}
trait PartitionBoth<L, R> {
    fn partition_map_both(self) -> (Vec<L>, Vec<R>);
}
impl<L, R, I: Iterator<Item = Either<L, R>>> PartitionBoth<L, R> for I {
    fn partition_map_both(self) -> (Vec<L>, Vec<R>) {
        let (mut l, mut r) = (vec![], vec![]);
        self.for_each(|e| match e {
            Left(x) => l.push(x),
            Right(x) => r.push(x),
        });
        (l, r)
    }
}
