use std::thread; use std::time::Duration; use std::sync::mpsc;
struct B(u8); impl Drop for B { fn drop(&mut self) { println!("drop {}", self.0); } }
fn nap(n: u64) { thread::sleep(Duration::from_millis(n)); }
struct H { h: Option<thread::JoinHandle<B>> }
fn main() {
    let h = thread::spawn(|| B(1)); nap(60); println!("a"); drop(h); println!("b");
    let h = thread::spawn(|| { nap(60); B(2) }); println!("c"); drop(h); println!("d"); nap(150); println!("e");
    thread::spawn(|| B(3)); nap(60); println!("f");
    { let _h = H { h: Some(thread::spawn(|| B(4))) }; nap(60); println!("g"); } println!("h");
    let h = thread::spawn(|| B(5)); let b = h.join().unwrap(); println!("i"); drop(b);
    let (tx, rx) = mpsc::channel(); let h = thread::spawn(move || { rx.recv().unwrap(); B(6) }); tx.send(()).unwrap(); let v = vec![h]; for h in v { let _ = h.join(); } println!("j");
    let mut x = H { h: None }; x.h = Some(thread::spawn(|| B(7))); nap(60); if let Some(h) = x.h.take() { println!("{}", h.is_finished()); } println!("k");
    thread::scope(|s| { s.spawn(|| B(8)); nap(60); println!("l"); }); println!("m");
}
