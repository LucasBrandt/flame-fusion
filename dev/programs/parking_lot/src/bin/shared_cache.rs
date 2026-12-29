//! A cache and a counter shared by threads, with lazily made globals.
use lazy_static::lazy_static;
use once_cell::sync::{Lazy, OnceCell};
use parking_lot::{Condvar, Mutex, MutexGuard, Once, RwLock, RwLockUpgradableReadGuard};
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;
use std::thread;

static NAMES: Lazy<Mutex<Vec<String>>> = Lazy::new(|| Mutex::new(vec!["root".to_string()]));
static CONFIG: OnceCell<(String, u16)> = OnceCell::new();
static START: Once = Once::new();
lazy_static! {
    static ref VOWELS: HashSet<char> = "aeiou".chars().collect();
    static ref LIMIT: usize = VOWELS.len() * 2;
}

#[derive(Default)]
struct Cache {
    map: RwLock<BTreeMap<u64, u64>>,
    misses: Mutex<u32>,
}
impl Cache {
    fn collatz(&self, n: u64) -> u64 {
        if n == 1 {
            return 0;
        }
        let map = self.map.upgradable_read();
        if let Some(steps) = map.get(&n) {
            return *steps;
        }
        drop(map);
        let steps = 1 + self.collatz(if n % 2 == 0 { n / 2 } else { 3 * n + 1 });
        let map = self.map.upgradable_read();
        if !map.contains_key(&n) {
            let mut map = RwLockUpgradableReadGuard::upgrade(map);
            map.insert(n, steps);
            *self.misses.lock() += 1;
        }
        steps
    }
}

fn main() {
    let cache = Arc::new(Cache::default());
    let handles: Vec<_> = (0..4u64).map(|t| {
        let cache = Arc::clone(&cache);
        thread::spawn(move || (1..=20).map(|n| cache.collatz(n * (t + 1))).max().unwrap())
    }).collect();
    println!("{:?}", handles.into_iter().map(|h| h.join().unwrap()).collect::<Vec<_>>());
    println!("{} {}", cache.map.read().len(), *cache.misses.lock() as usize == cache.map.read().len());

    let pair = Arc::new((Mutex::new(false), Condvar::new()));
    let other = pair.clone();
    let t = thread::spawn(move || {
        *other.0.lock() = true;
        other.1.notify_one();
    });
    let mut ready = pair.0.lock();
    while !*ready {
        pair.1.wait(&mut ready);
    }
    println!("ready {}", *ready);
    drop(ready);
    t.join().unwrap();

    NAMES.lock().push("ann".into());
    println!("{:?} {:?}", NAMES.lock(), NAMES.try_lock().map(|g| g.len()));
    println!("{:?} {:?}", CONFIG.get(), CONFIG.get_or_init(|| ("localhost".into(), 80)));
    println!("{:?} {}", CONFIG.set(("x".into(), 1)), CONFIG.get().unwrap().1);
    for _ in 0..3 {
        START.call_once(|| println!("once"));
    }
    println!("{} {}", "programming".chars().filter(|c| VOWELS.contains(c)).count(), *LIMIT);
    let m = Mutex::new((1, "two"));
    {
        let mut second = MutexGuard::map(m.lock(), |t| &mut t.1);
        *second = "deux";
    }
    println!("{:?} {:?}", m, m.lock().1);
}
