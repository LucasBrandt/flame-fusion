// Names that generated code uses for itself must not be the program's.
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

#[derive(Default, Clone)]
struct Fx(u64);

impl Hasher for Fx {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for x in bytes {
            self.0 = (self.0.rotate_left(5) ^ *x as u64).wrapping_mul(0x517cc1b727220a95);
        }
    }
}

type Map<K, V> = HashMap<K, V, BuildHasherDefault<Fx>>;

fn main() {
    let (h, s, k) = (1, 2, 3);
    let mut m: Map<i32, i32> = Map::default();
    m.insert(k, s);
    let set: HashSet<(i32, i32), BuildHasherDefault<Fx>> = [(h, s), (s, k)].into_iter().collect();
    println!("{h} {s} {k} {m:?} {set:?} {}", set.contains(&(h, s)));

    let (i, x) = (1, 2);
    let mut v = vec![5, 3, 8, 1, 9];
    println!("{:?}", v.select_nth_unstable(x).1);
    println!("{:?}", v.select_nth_unstable_by_key(i + 1, |a| i32::abs_diff(*a, (x * i) as i32)).1);
    println!("{:?}", v.select_nth_unstable_by(x + i, |a, b| (b % (x as i32 + 1)).cmp(&(a % (x as i32 + 1))).then(a.cmp(b))).1);
    println!("{i} {x} {v:?}");
}
