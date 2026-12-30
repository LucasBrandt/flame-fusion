// Handles of threads, swapped while the threads run: which one ends, fails or is which goes along with the handle.
use std::thread::{self, JoinHandle, Thread};
use std::sync::mpsc;
struct Pool { hs: Vec<JoinHandle<i32>>, last: Option<JoinHandle<i32>>, main: Thread }
fn sw<T>(a: &mut T, b: &mut T) { std::mem::swap(a, b) }
fn put(h: &mut JoinHandle<i32>, n: i32) -> i32 { std::mem::replace(h, thread::spawn(move || n)).join().unwrap() }
fn main() {
    let (go, wait) = mpsc::channel::<()>();
    let mut a = thread::spawn(move || { let _ = wait.recv(); panic!("a") });
    let mut b = thread::spawn(|| 2);
    while !b.is_finished() { thread::yield_now(); }
    sw(&mut a, &mut b);
    drop(go);
    println!("{:?} {}", a.join().ok(), b.join().is_err());
    let mut t = thread::current();
    let mut u = thread::Builder::new().name("other".into()).spawn(|| thread::current()).unwrap().join().unwrap();
    println!("{:?} {:?}", t.name(), u.name());
    let keep = u.clone();
    sw(&mut t, &mut u);
    println!("{:?} {:?} {:?} {:?}", t.name(), u.name(), thread::current().name(), keep.name());
    println!("{} {}", u.id() == thread::current().id(), t.id() == keep.id());
    let mut p = Pool { hs: (0..3).map(|i| thread::spawn(move || i)).collect(), last: None, main: thread::current() };
    println!("{}", put(&mut p.hs[1], 10));
    p.last = Some(p.hs.swap_remove(0));
    for h in &mut p.hs { print!("{} ", put(h, 7)); }
    if let Some(h) = &mut p.last { println!("{}", put(h, 8)); }
    if let Some(h) = p.last.take() { println!("{}", h.join().unwrap()); }
    sw(&mut p.main, &mut t);
    println!("{:?} {}", p.main.name(), p.hs.into_iter().map(|h| h.join().unwrap()).sum::<i32>());
    thread::scope(|s| { let mut a = s.spawn(|| 1); let mut b = s.spawn(|| 2); sw(&mut a, &mut b); println!("{} {}", a.join().unwrap(), b.join().unwrap()); });
}
