use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::panic::{catch_unwind, AssertUnwindSafe};

struct Rng(u64);
impl Rng {
    fn next(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

fn check(tag: &str, list: &[(u32, u32)]) {
    let mut h: u64 = 1469598103934665603;
    for (a, b) in list {
        h = (h ^ (*a as u64 * 100003 + *b as u64)).wrapping_mul(1099511628211);
    }
    println!("{tag} {} {:x}", list.len(), h);
}

#[derive(Clone, Copy)]
struct Big([u64; 13], u32);

#[derive(Clone)]
struct Loud<'a>(u32, u32, &'a Cell<u32>);
impl PartialEq for Loud<'_> {
    fn eq(&self, o: &Self) -> bool { self.0 == o.0 }
}
impl Eq for Loud<'_> {}
impl PartialOrd for Loud<'_> {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> { Some(self.cmp(o)) }
}
impl Ord for Loud<'_> {
    fn cmp(&self, o: &Self) -> Ordering {
        self.2.set(self.2.get() + 1);
        self.0.cmp(&o.0)
    }
}

fn main() {
    let mut rng = Rng(88172645463325252);
    for n in [5usize, 15, 20, 21, 33, 50, 64, 100, 300, 1000, 5000] {
        for range in [3u64, 40, 100000] {
            let base: Vec<(u32, u32)> = (0..n).map(|i| (rng.next(range) as u32, i as u32)).collect();
            let mut v = base.clone();
            v.sort_unstable_by_key(|p| p.0);
            check("key", &v);
            let mut v: Vec<(u32, u32, u64)> = base.iter().map(|p| (p.0, p.1, 0)).collect();
            v.sort_unstable_by(|a, b| b.0.cmp(&a.0));
            check("general", &v.iter().map(|p| (p.0, p.1)).collect::<Vec<_>>());
            let mut v: Vec<(u32, String)> = base.iter().map(|p| (p.0, p.1.to_string())).collect();
            v.sort_unstable_by(|a, b| a.0.cmp(&b.0));
            check("string", &v.iter().map(|p| (p.0, p.1.parse().unwrap())).collect::<Vec<_>>());
            let mut v: Vec<Big> = base.iter().map(|p| Big([p.0 as u64; 13], p.1)).collect();
            v.sort_unstable_by_key(|b| b.0[3]);
            check("big", &v.iter().map(|p| (p.0[0] as u32, p.1)).collect::<Vec<_>>());
            let mut v: Vec<(u32, RefCell<u32>)> = base.iter().map(|p| (p.0, RefCell::new(p.1))).collect();
            v.sort_unstable_by(|a, b| a.0.cmp(&b.0));
            check("cells", &v.iter().map(|p| (p.0, *p.1.borrow())).collect::<Vec<_>>());

            let mut count = 0;
            let mut v = base.clone();
            v.sort_by(|a, b| { count += 1; a.0.cmp(&b.0) });
            check(&format!("stable {count}"), &v);
            let mut count = 0;
            let mut v: Vec<(u32, String)> = base.iter().map(|p| (p.0, p.1.to_string())).collect();
            v.sort_by(|a, b| { count += 1; a.0.cmp(&b.0) });
            println!("strings {count}");
            let mut count = 0;
            let mut v = base.clone();
            v.sort_by_key(|a| { count += 1; a.0 });
            println!("keys {count}");
            let mut count = 0;
            let mut v = base.clone();
            v.sort_unstable_by(|a, b| { count += 1; a.0.cmp(&b.0) });
            check(&format!("unstable {count}"), &v);
            let mut v = base.clone();
            v[n / 3..].sort_unstable_by(|a, b| a.0.cmp(&b.0));
            check("part", &v);

            let c = Cell::new(0);
            let mut v: Vec<Loud> = base.iter().map(|p| Loud(p.0, p.1, &c)).collect();
            v.sort();
            let one = c.get();
            v.reverse();
            v.sort_unstable();
            check(&format!("loud {one} {}", c.get()), &v.iter().map(|p| (p.0, p.1)).collect::<Vec<_>>());

            for i in [0, 1, n / 2, n * 3 / 4, n - 1] {
                let mut v = base.clone();
                let (_, mid, _) = v.select_nth_unstable_by_key(i, |p| p.0);
                print!("{:?} ", mid.0);
                check("select", &v);
            }
            let mut v: Vec<u32> = base.iter().map(|p| p.0).collect();
            v.sort();
            println!("{:?} {:?} {}", v.binary_search(&2), v.binary_search_by(|x| x.cmp(&1)), v.partition_point(|x| *x < 3));
        }
    }
    // Patterns
    for n in [40usize, 200, 5000] {
        let up: Vec<(u32, u32)> = (0..n).map(|i| (i as u32 / 3, i as u32)).collect();
        let mut down = up.clone();
        down.reverse();
        let mut saw: Vec<(u32, u32)> = (0..n).map(|i| ((i % 70) as u32, i as u32)).collect();
        let organ: Vec<(u32, u32)> = (0..n).map(|i| (i.min(n - i) as u32, i as u32)).collect();
        for (name, base) in [("up", &up), ("down", &down), ("saw", &saw), ("organ", &organ)] {
            let (mut a, mut b) = (0, 0);
            let mut v = base.clone();
            v.sort_by(|x, y| { a += 1; x.0.cmp(&y.0) });
            let mut w = base.clone();
            w.sort_unstable_by(|x, y| { b += 1; x.0.cmp(&y.0) });
            check(&format!("{name} {a}"), &v);
            check(&format!("{name} {b}"), &w);
        }
        saw.sort_by_cached_key(|p| std::cmp::Reverse(p.0));
        check("cached", &saw);
    }
    // Panicking half way: whatever is left is a permutation, in std's own order.
    std::panic::set_hook(Box::new(|_| {}));
    for n in [10usize, 30, 100, 600] {
        for stop in [3, 17, 60, 250, 900] {
            let base: Vec<(u32, u32)> = (0..n).map(|i| (rng.next(50) as u32, i as u32)).collect();
            let (mut v, mut w) = (base.clone(), base.clone());
            let mut k = 0;
            let a = catch_unwind(AssertUnwindSafe(|| v.sort_by(|x, y| { k += 1; if k == stop { panic!("stop") } x.0.cmp(&y.0) }))).is_err();
            let mut k = 0;
            let b = catch_unwind(AssertUnwindSafe(|| w.sort_unstable_by(|x, y| { k += 1; if k == stop { panic!("stop") } x.0.cmp(&y.0) }))).is_err();
            check(&format!("{a}"), &v);
            check(&format!("{b}"), &w);
        }
    }
    // Not an order at all.
    let mut v: Vec<u32> = (0..60).collect();
    let mut flip = 0;
    let r = catch_unwind(AssertUnwindSafe(|| v.sort_by(|_, _| { flip += 1; if flip % 3 == 0 { Ordering::Less } else { Ordering::Greater } })));
    println!("{:?} {flip}", r.map_err(|e| e.downcast_ref::<&str>().map(|s| s.to_string())));
}
