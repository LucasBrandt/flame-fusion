//! A pipeline of workers with channels, scoped threads and a shared queue.
use crossbeam::channel::{bounded, select, unbounded, RecvTimeoutError, TryRecvError};
use crossbeam::queue::{ArrayQueue, SegQueue};
use crossbeam::thread;
use std::time::Duration;

fn main() {
    let (jobs, inbox) = bounded::<u64>(4);
    let (results, outbox) = unbounded();
    thread::scope(|s| {
        for id in 0..3 {
            let inbox = inbox.clone();
            let results = results.clone();
            s.spawn(move |_| {
                for n in inbox {
                    let _ = id;
                    results.send((n, (1..=n).product::<u64>())).unwrap();
                }
            });
        }
        drop(results);
        for n in 1..=8 {
            jobs.send(n).unwrap();
        }
        drop(jobs);
    })
    .unwrap();
    let mut all: Vec<_> = outbox.iter().collect();
    all.sort();
    println!("{all:?}");

    let queue = SegQueue::new();
    let numbers = [3, 1, 4, 1, 5, 9, 2, 6];
    thread::scope(|s| {
        for part in numbers.chunks(3) {
            let queue = &queue;
            s.spawn(move |_| queue.push(part.iter().sum::<i32>()));
        }
    })
    .unwrap();
    let mut sums = Vec::new();
    while let Some(x) = queue.pop() {
        sums.push(x);
    }
    sums.sort_unstable();
    println!("{sums:?} {}", queue.is_empty());

    let small = ArrayQueue::new(2);
    println!("{:?} {:?} {:?}", small.push('a'), small.push('b'), small.push('c'));
    println!("{:?} full={} len={}", small.force_push('d'), small.is_full(), small.len());

    let (tx, rx) = unbounded::<&str>();
    let (tx2, rx2) = unbounded::<i32>();
    println!("{:?}", rx.try_recv() == Err(TryRecvError::Empty));
    println!("{:?}", rx.recv_timeout(Duration::from_millis(5)) == Err(RecvTimeoutError::Timeout));
    tx2.send(7).unwrap();
    select! {
        recv(rx) -> m => println!("text {m:?}"),
        recv(rx2) -> m => println!("number {m:?}"),
    }
    drop(tx);
    println!("{:?} {}", rx.recv(), rx.recv().unwrap_err());
}
