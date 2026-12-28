use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::thread;
use std::time::Duration;

static HITS: AtomicUsize = AtomicUsize::new(0);

struct Account {
    balance: i64,
}

fn worker(id: usize, tx: mpsc::Sender<(usize, u64)>) {
    let mut sum = 0u64;
    for i in 0..=(id as u64 * 100) {
        sum += i;
    }
    HITS.fetch_add(1, Ordering::SeqCst);
    tx.send((id, sum)).unwrap();
}

fn main() {
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];
    for i in 0..8 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..200 {
                *counter.lock().unwrap() += 1;
            }
            i * i
        }));
    }
    let squares: Vec<i32> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    println!(
        "{} {:?} rc={}",
        *counter.lock().unwrap(),
        squares,
        Arc::strong_count(&counter)
    );

    let (tx, rx) = mpsc::channel();
    for id in 1..=4 {
        let tx = tx.clone();
        thread::spawn(move || worker(id, tx));
    }
    drop(tx);
    let mut got: Vec<(usize, u64)> = rx.iter().collect();
    got.sort();
    println!("{:?} hits={}", got, HITS.load(Ordering::SeqCst));

    let (tx, rx) = mpsc::sync_channel::<String>(1);
    let producer = thread::spawn(move || {
        for w in ["a", "b", "c"] {
            tx.send(w.to_string()).unwrap();
        }
    });
    for s in rx {
        print!("{} ", s);
    }
    producer.join().unwrap();
    println!();

    let mut data = vec![1, 2, 3, 4, 5, 6];
    let total = AtomicUsize::new(0);
    thread::scope(|s| {
        for chunk in data.chunks_mut(2) {
            let total = &total;
            s.spawn(move || {
                for x in chunk.iter_mut() {
                    *x *= 10;
                    total.fetch_add(*x as usize, Ordering::Relaxed);
                }
            });
        }
    });
    println!("{:?} {}", data, total.load(Ordering::Relaxed));

    let lock = RwLock::new(vec![1]);
    {
        let r1 = lock.read().unwrap();
        let r2 = lock.read().unwrap();
        println!("{} {}", r1.len(), r2[0]);
    }
    lock.write().unwrap().push(2);
    println!("{:?}", *lock.read().unwrap());

    let pair = Arc::new((Mutex::new(false), Condvar::new()));
    let pair2 = Arc::clone(&pair);
    let t = thread::spawn(move || {
        thread::sleep(Duration::from_millis(5));
        let (lock, cv) = &*pair2;
        *lock.lock().unwrap() = true;
        cv.notify_one();
    });
    let (lock, cv) = &*pair;
    let mut ready = lock.lock().unwrap();
    while !*ready {
        ready = cv.wait(ready).unwrap();
    }
    println!("ready {}", *ready);
    drop(ready);
    t.join().unwrap();

    let bad = thread::spawn(|| {
        if HITS.load(Ordering::SeqCst) > 0 {
            panic!("thread went wrong");
        }
        5
    });
    match bad.join() {
        Ok(n) => println!("fine {}", n),
        Err(e) => println!("joined a panic: {:?}", e.downcast_ref::<&str>()),
    }

    let m = Arc::new(Mutex::new(Account { balance: 100 }));
    let m2 = m.clone();
    let _ = thread::spawn(move || {
        let mut g = m2.lock().unwrap();
        g.balance -= 50;
        panic!("poison");
    })
    .join();
    println!("poisoned {}", m.is_poisoned());
    let g = m.lock().unwrap_or_else(|e| e.into_inner());
    println!("balance {}", g.balance);
    let flag = AtomicBool::new(false);
    println!(
        "{:?} {:?}",
        flag.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst),
        flag.swap(false, Ordering::SeqCst)
    );
    let r = rx_timeout();
    println!("{}", r);
}

fn rx_timeout() -> bool {
    let (_tx, rx) = mpsc::channel::<i32>();
    rx.recv_timeout(Duration::from_millis(2)).is_err() && rx.try_recv().is_err()
}
