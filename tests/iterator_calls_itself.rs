// An iterator whose next() calls next(), made with two closures: both versions are one method.
use std::collections::HashSet;
use std::hash::Hash;

struct Reachable<N, F> {
    to_see: Vec<N>,
    seen: HashSet<N>,
    next: F,
}

fn reach<N, F, I>(start: N, next: F) -> Reachable<N, F>
where
    N: Eq + Hash + Clone,
    F: FnMut(&N) -> I,
    I: IntoIterator<Item = N>,
{
    Reachable { to_see: vec![start], seen: HashSet::new(), next }
}

impl<N, F, I> Iterator for Reachable<N, F>
where
    N: Eq + Hash + Clone,
    F: FnMut(&N) -> I,
    I: IntoIterator<Item = N>,
{
    type Item = N;
    fn next(&mut self) -> Option<N> {
        let n = self.to_see.pop()?;
        if self.seen.contains(&n) {
            return self.next();
        }
        self.seen.insert(n.clone());
        let mut found = Vec::new();
        for s in (self.next)(&n) {
            if !self.seen.contains(&s) {
                found.push(s.clone());
            }
        }
        self.to_see.extend(found.into_iter().rev());
        Some(n)
    }
}

fn main() {
    let it = reach(0, |&n| [n + 1, n + 5].into_iter().filter(|&x| x <= 10));
    println!("{:?}", it.collect::<Vec<_>>());
    let it = reach(0, |&n| [n + 2, n + 5].into_iter().filter(|&x| x <= 10));
    println!("{:?}", it.collect::<Vec<_>>());
    let mut it = reach(1u8, |&n| if n < 100 { vec![n * 2] } else { vec![] });
    println!("{:?} {}", it.next(), it.count());
}
