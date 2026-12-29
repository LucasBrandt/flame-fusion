//# crossbeam-utils = "0.8"
use crossbeam_utils::{atomic::AtomicCell, sync::{Parker, ShardedLock, WaitGroup}, thread, Backoff, CachePadded};
fn main() {
    let arr = vec![1, 2, 3];
    let cell = AtomicCell::new(0i32);
    thread::scope(|s| {
        for x in &arr {
            let cell = &cell;
            s.spawn(move |_| cell.fetch_add(*x));
        }
    }).unwrap();
    println!("{} {}", cell.load(), cell.swap(9));
    let c = CachePadded::new(5);
    println!("{:?} {}", c, *c + 1);
    let wg = WaitGroup::new();
    let w = wg.clone();
    std::thread::spawn(move || drop(w));
    wg.wait();
    let p = Parker::new();
    p.unparker().unpark();
    p.park();
    let l = ShardedLock::new(1);
    *l.write().unwrap() += 1;
    println!("{:?} {}", *l.read().unwrap(), Backoff::new().is_completed());
}
