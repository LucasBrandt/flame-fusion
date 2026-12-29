//! Threads: a pool with results by ticket, a pipeline over bounded channels, scoped map-reduce.

use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{self, sync_channel, Receiver, RecvTimeoutError, SyncSender, TryRecvError, TrySendError};
use std::sync::{Arc, Barrier, Condvar, Mutex, RwLock};
use std::thread::{self, JoinHandle};
use std::time::Duration;

type Job = Box<dyn FnOnce() + Send + 'static>;

struct Pool {
    sender: Option<mpsc::Sender<Job>>,
    workers: Vec<JoinHandle<usize>>,
}

struct Ticket<T>(Arc<(Mutex<Option<thread::Result<T>>>, Condvar)>);

impl<T> Ticket<T> {
    fn wait(self) -> thread::Result<T> {
        let (lock, ready) = &*self.0;
        let mut slot = ready.wait_while(lock.lock().unwrap(), |s| s.is_none()).unwrap();
        slot.take().unwrap()
    }
}

impl Pool {
    fn new(n: usize) -> Pool {
        let (sender, receiver) = mpsc::channel::<Job>();
        let receiver = Arc::new(Mutex::new(receiver));
        let workers = (0..n)
            .map(|i| {
                let receiver = Arc::clone(&receiver);
                thread::Builder::new()
                    .name(format!("worker-{i}"))
                    .spawn(move || {
                        let mut done = 0;
                        loop {
                            let job = match receiver.lock().unwrap().recv() {
                                Ok(job) => job,
                                Err(_) => return done,
                            };
                            job();
                            done += 1;
                        }
                    })
                    .expect("spawn")
            })
            .collect();
        Pool { sender: Some(sender), workers }
    }

    fn submit<T, F>(&self, f: F) -> Ticket<T>
    where
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
    {
        let cell = Arc::new((Mutex::new(None), Condvar::new()));
        let out = cell.clone();
        self.sender
            .as_ref()
            .unwrap()
            .send(Box::new(move || {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));
                *out.0.lock().unwrap() = Some(result);
                out.1.notify_all();
            }))
            .unwrap();
        Ticket(cell)
    }

    fn shutdown(mut self) -> usize {
        drop(self.sender.take());
        self.workers.drain(..).map(|w| w.join().unwrap()).sum()
    }
}

fn collatz(mut n: u64) -> u32 {
    let mut steps = 0;
    while n != 1 {
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
    steps
}

fn stage<A, B, F>(input: Receiver<A>, cap: usize, f: F) -> (Receiver<B>, JoinHandle<u32>)
where
    A: Send + 'static,
    B: Send + 'static,
    F: Fn(A) -> Option<B> + Send + 'static,
{
    let (tx, rx) = sync_channel(cap);
    let h = thread::spawn(move || {
        let mut dropped = 0;
        for a in input {
            match f(a) {
                Some(b) => {
                    if tx.send(b).is_err() {
                        break;
                    }
                }
                None => dropped += 1,
            }
        }
        dropped
    });
    (rx, h)
}

fn count_words(text: &str, threads: usize) -> BTreeMap<String, usize> {
    let lines: Vec<&str> = text.lines().collect();
    let size = lines.len().div_ceil(threads).max(1);
    let partial: Vec<HashMap<&str, usize>> = thread::scope(|s| {
        let handles: Vec<_> = lines
            .chunks(size)
            .map(|chunk| {
                s.spawn(move || {
                    let mut m = HashMap::new();
                    for w in chunk.iter().flat_map(|l| l.split(|c: char| !c.is_alphabetic())).filter(|w| !w.is_empty()) {
                        *m.entry(w).or_insert(0) += 1;
                    }
                    m
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut total = BTreeMap::new();
    for m in partial {
        for (w, n) in m {
            *total.entry(w.to_lowercase()).or_insert(0) += n;
        }
    }
    total
}

fn parallel_sum(data: &mut [u64], parts: usize) -> u64 {
    let total = AtomicU64::new(0);
    let len = data.len().div_ceil(parts);
    thread::scope(|s| {
        for part in data.chunks_mut(len) {
            let total = &total;
            s.spawn(move || {
                part.iter_mut().for_each(|x| *x = x.pow(2) % 1009);
                total.fetch_add(part.iter().sum(), Ordering::Relaxed);
            });
        }
    });
    total.into_inner()
}

struct Account {
    id: usize,
    balance: Mutex<i64>,
}

fn transfer(a: &Account, b: &Account, amount: i64) -> bool {
    // always lock in the order of ids
    let (first, second) = if a.id < b.id { (a, b) } else { (b, a) };
    let mut g1 = first.balance.lock().unwrap();
    let mut g2 = second.balance.lock().unwrap();
    let (from, to) = if a.id < b.id { (&mut *g1, &mut *g2) } else { (&mut *g2, &mut *g1) };
    if *from < amount {
        return false;
    }
    *from -= amount;
    *to += amount;
    true
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let pool = Pool::new(3);
    let tickets: Vec<(u64, Ticket<u32>)> =
        [27, 97, 871, 0, 6171].into_iter().map(|n| (n, pool.submit(move || {
            if n == 0 {
                panic!("collatz of {n} never ends");
            }
            collatz(n)
        }))).collect();
    for (n, t) in tickets {
        match t.wait() {
            Ok(steps) => println!("collatz {n}: {steps}"),
            Err(p) => println!("collatz {n}: {}", p.downcast_ref::<String>().map_or("?", |s| s)),
        }
    }
    let named = pool.submit(|| thread::current().name().map(|n| n.starts_with("worker-")));
    println!("named {:?}", named.wait().unwrap());
    println!("pool ran {} jobs", pool.shutdown());
    let _ = std::panic::take_hook();

    let (tx, rx): (SyncSender<u32>, _) = sync_channel(1);
    let producer = thread::spawn(move || (1..=30).filter(|&i| tx.send(i).is_ok()).count());
    let (odd, h1) = stage(rx, 2, |x| (x % 2 == 1).then_some(x));
    let (labels, h2) = stage(odd, 1, |x: u32| x.checked_mul(x).filter(|s| s % 5 != 0).map(|s| format!("{x}^2={s}")));
    let out: Vec<String> = labels.into_iter().collect();
    println!("{}", out.join(" "));
    println!("sent {}, dropped {} and {}", producer.join().unwrap(), h1.join().unwrap(), h2.join().unwrap());

    let text = "The cat sat.\nThe dog sat, the cat ran!\n\nA dog, a cat; a cow\nran and RAN";
    for n in [1, 2, 8] {
        println!("{n}: {:?}", count_words(text, n));
    }

    let mut data: Vec<u64> = (1..=1000).collect();
    println!("{} {:?}", parallel_sum(&mut data, 7), &data[..5]);

    let accounts: Arc<Vec<Account>> = Arc::new((0..4).map(|id| Account { id, balance: Mutex::new(100) }).collect());
    let refused = Arc::new(AtomicUsize::new(0));
    let start = Arc::new(Barrier::new(4));
    let hs: Vec<_> = (0..4usize)
        .map(|t| {
            let (accounts, refused, start) = (accounts.clone(), refused.clone(), start.clone());
            thread::spawn(move || {
                let leader = start.wait().is_leader();
                for i in 0..50 {
                    let (a, b) = ((t + i) % 4, (t + i * 3 + 1) % 4);
                    if a != b && !transfer(&accounts[a], &accounts[b], 1 + (i as i64 % 3)) {
                        refused.fetch_add(1, Ordering::SeqCst);
                    }
                }
                leader
            })
        })
        .collect();
    let leaders = hs.into_iter().filter_map(|h| h.join().ok()).filter(|&l| l).count();
    let sum: i64 = accounts.iter().map(|a| *a.balance.lock().unwrap()).sum();
    println!("sum {sum}, leaders {leaders}, refused at most 200: {}", refused.load(Ordering::SeqCst) <= 200);

    let (tx, rx) = sync_channel::<i32>(1);
    println!("{:?} {:?}", tx.try_send(1), matches!(tx.try_send(2), Err(TrySendError::Full(2))));
    println!("{:?} {:?}", rx.try_recv(), rx.try_recv() == Err(TryRecvError::Empty));
    println!("{:?}", rx.recv_timeout(Duration::from_millis(5)) == Err(RecvTimeoutError::Timeout));
    drop(tx);
    println!("{:?} {}", rx.try_recv(), rx.recv().unwrap_err());

    let shared = Arc::new(RwLock::new(vec![1, 2, 3]));
    let poisoned = {
        let shared = shared.clone();
        thread::spawn(move || {
            let mut g = shared.write().unwrap();
            g.push(4);
            std::panic::resume_unwind(Box::new("silent"));
        })
        .join()
    };
    println!("{:?}", poisoned.unwrap_err().downcast_ref::<&str>());
    println!("poisoned {} {:?}", shared.is_poisoned(), shared.read().map(|g| g.len()).unwrap_or_else(|e| e.into_inner().len() + 100));
    shared.clear_poison();
    println!("{:?}", shared.read().unwrap());
}
