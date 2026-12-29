// Threads that wait by looking at an atomic in a loop, in several ways.
use std::sync::{atomic::{AtomicBool, AtomicUsize, Ordering::*}, Arc}; use std::thread;
fn ready(f: &AtomicBool) -> bool { f.load(Acquire) }
fn main() {
    let t = Arc::new(AtomicUsize::new(0)); let mut hs = Vec::new();
    for me in 0..4 { let t = t.clone(); hs.push(thread::spawn(move || { for _ in 0..200 { loop { if t.load(Acquire) % 4 == me { break; } } t.fetch_add(1, Release); } })); }
    for h in hs { h.join().unwrap(); } println!("{}", t.load(SeqCst));
    let f = Arc::new(AtomicBool::new(false)); let g = f.clone(); let mut n = 0u64;
    for _ in 0..200 { f.store(false, SeqCst); let g = g.clone(); let h = thread::spawn(move || { g.store(true, Release); }); loop { if ready(&f) { break; } std::hint::spin_loop(); } n += 1; h.join().unwrap(); } println!("{n}");
    let l = Arc::new(AtomicBool::new(false)); let c = Arc::new(AtomicUsize::new(0));
    let hs: Vec<_> = (0..4).map(|_| { let (l, c) = (l.clone(), c.clone()); thread::spawn(move || for _ in 0..200 { loop { match l.compare_exchange(false, true, Acquire, Relaxed) { Ok(_) => break, Err(_) => continue } } let x = c.load(Relaxed); thread::yield_now(); c.store(x + 1, Relaxed); l.store(false, Release); }) }).collect();
    for h in hs { h.join().unwrap(); } println!("{}", c.load(SeqCst));
}
