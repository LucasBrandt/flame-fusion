// Senders that never stop: whoever receives a little of it gets its turn, and the end of one side is noticed by the other.
use std::sync::mpsc::{Receiver, channel};
use std::thread::{self, JoinHandle};

fn numbers(step: u64) -> (Receiver<u64>, JoinHandle<bool>) {
    let (to, from) = channel();
    let sender = thread::spawn(move || {
        let mut n = 0;
        while to.send(n).is_ok() {
            n += step;
        }
        let failed = to.send(n);
        failed.unwrap_err().0 == n
    });
    (from, sender)
}

trait Show {
    fn show(&self) -> String;
}
impl Show for i32 {
    fn show(&self) -> String {
        format!("number {self}")
    }
}
struct Loud(i32);
impl Show for Loud {
    fn show(&self) -> String {
        format!("loud {}", self.0)
    }
}
impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let (a, b, c) = (numbers(1), numbers(2), numbers(3));
    for _ in 0..100 {
        println!("{} {} {}", a.0.recv().unwrap(), b.0.recv().unwrap(), c.0.recv().unwrap());
    }
    for (from, sender) in [a, b, c] {
        drop(from);
        println!("{}", sender.join().unwrap());
    }

    // More than one turn's worth, in order, and all of it although the sender is gone.
    let (to, from) = channel();
    for i in 0..10_000 {
        to.send(i).unwrap();
    }
    drop(to);
    println!("{}", from.iter().zip(0..).filter(|(x, i)| x == i).count());
    println!("{:?}", from.recv());

    // What is left when the receiver goes is dropped, whatever came first.
    let (to, from) = channel::<Box<dyn Show>>();
    to.send(Box::new(1)).unwrap();
    to.send(Box::new(2)).unwrap();
    to.send(Box::new(Loud(3))).unwrap();
    to.send(Box::new(Loud(4))).unwrap();
    println!("{}", from.recv().unwrap().show());
    drop(from);
    println!("{}", to.send(Box::new(Loud(5))).is_err());
}
