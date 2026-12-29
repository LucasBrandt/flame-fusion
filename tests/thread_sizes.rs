// How large the handles of threads are.
use std::mem::size_of; use std::thread::{self, Thread}; use std::cell::Cell; use std::sync::atomic::AtomicBool;
struct W { t: Cell<Option<Thread>>, s: AtomicBool, n: *const W }
fn main() { println!("{} {} {} {}", size_of::<Thread>(), size_of::<Option<Thread>>(), size_of::<W>(), size_of::<Cell<Option<Thread>>>()); println!("{} {}", size_of::<thread::JoinHandle<()>>(), size_of::<Option<thread::JoinHandle<u8>>>()); }
