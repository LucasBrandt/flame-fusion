// What a comparison does to a cell of any kind shows how often std compares, and what with what.
use std::cell::{Cell, OnceCell, RefCell};
use std::sync::{OnceLock, RwLock};

fn numbers() -> Vec<i32> {
    (0..40).map(|i| i * 7919 % 41).collect()
}

struct Asked {
    first: OnceLock<i32>,
    times: i32,
}

fn main() {
    let locked = RwLock::new(Vec::new());
    let mut v = numbers();
    v.sort_by(|a, b| {
        locked.write().unwrap().push(*a);
        a.cmp(b)
    });
    let seen = locked.into_inner().unwrap();
    println!("{} {:?}", seen.len(), &seen[..12]);

    let first = OnceCell::new();
    let mut v = numbers();
    v.sort_unstable_by(|a, b| {
        first.get_or_init(|| (*a, *b));
        a.cmp(b)
    });
    println!("{:?} {:?}", first.get(), &v[..5]);

    let once = OnceLock::new();
    let mut v = numbers();
    v.sort_by_key(|a| *once.get_or_init(|| *a) + a);
    println!("{:?} {:?}", once.get(), &v[..5]);

    // Ties that somebody can tell apart by the cells in them.
    let mut v: Vec<(i32, Asked)> = (0..30).map(|i| (i % 3, Asked { first: OnceLock::new(), times: i })).collect();
    v.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    for (i, (_, a)) in v.iter().enumerate() {
        a.first.set(i as i32 * 2).unwrap();
    }
    println!("{:?}", v.iter().map(|(n, a)| (*n, a.times, a.first.get().copied())).collect::<Vec<_>>());

    let counted = Cell::new(0);
    let list = RefCell::new(Vec::new());
    let mut v = numbers();
    v.select_nth_unstable_by(9, |a, b| {
        counted.set(counted.get() + 1);
        list.borrow_mut().push(a + b);
        a.cmp(b)
    });
    println!("{} {} {:?}", v[9], counted.get(), list.borrow().iter().take(8).collect::<Vec<_>>());
}
