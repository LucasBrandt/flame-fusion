//# crossbeam-deque = "0.8"
use crossbeam_deque::{Injector, Steal, Worker};
fn main() {
    let w = Worker::new_lifo();
    let s = w.stealer();
    for i in 1..=4 { w.push(i) }
    println!("{:?} {:?} {:?}", s.steal(), w.pop(), w.len());
    let q = Injector::new();
    for i in 0..5 { q.push(i) }
    let f = Worker::new_fifo();
    println!("{:?} {}", q.steal_batch_and_pop(&f), f.is_empty());
    println!("{:?}", std::iter::repeat_with(|| q.steal()).find(|s| !s.is_retry()).and_then(Steal::success).is_some());
}
