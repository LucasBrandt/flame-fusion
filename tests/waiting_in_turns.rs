// Threads that wait for their turn by looking again and again, which must not take a tenth of a second for each look.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::thread;

fn main() {
    // By locking.
    let turn = Arc::new(Mutex::new((0usize, Vec::new())));
    let threads: Vec<_> = (0..4)
        .map(|me| {
            let turn = Arc::clone(&turn);
            thread::spawn(move || {
                for round in 0..100 {
                    loop {
                        let mut t = turn.lock().unwrap();
                        if t.0 % 4 == me {
                            t.0 += 1;
                            t.1.push(round * 10 + me);
                            break;
                        }
                    }
                }
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    let t = turn.lock().unwrap();
    println!("{} {:?} {:?}", t.0, &t.1[..6], &t.1[397..]);

    // By a hint.
    let next = AtomicUsize::new(0);
    let order = Mutex::new(vec![]);
    thread::scope(|s| {
        for me in 0..4 {
            let (next, order) = (&next, &order);
            s.spawn(move || {
                for _ in 0..50 {
                    while next.load(Ordering::Acquire) % 4 != me {
                        std::hint::spin_loop();
                    }
                    order.lock().unwrap().push(me);
                    next.fetch_add(1, Ordering::Release);
                }
            });
        }
    });
    let order = order.into_inner().unwrap();
    println!("{} {}", order.len(), order.iter().enumerate().all(|(i, &x)| i % 4 == x));

    // By nothing at all, and with a lock for reading.
    let next = AtomicUsize::new(0);
    let shared = RwLock::new(0);
    thread::scope(|s| {
        for me in 0..4 {
            let (next, shared) = (&next, &shared);
            s.spawn(move || {
                for _ in 0..25 {
                    while next.load(Ordering::SeqCst) % 4 != me {}
                    next.fetch_add(1, Ordering::SeqCst);
                    while *shared.read().unwrap() % 4 != me {}
                    *shared.write().unwrap() += 1;
                }
            });
        }
    });
    println!("{} {}", next.into_inner(), shared.into_inner().unwrap());
}
