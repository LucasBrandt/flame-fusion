use std::io::{self, BufRead, Read}; use std::thread; use std::sync::mpsc::channel; use std::time::Duration;
fn main() {
  let (tx, rx) = channel(); let (go, start) = channel::<()>();
  let a = thread::spawn(move || { let mut l = io::stdin().lock(); tx.send(()).unwrap(); let mut out = vec![]; for _ in 0..3 { let mut s = String::new(); l.read_line(&mut s).unwrap(); out.push(s.trim().to_string()); thread::sleep(Duration::from_millis(15)); } start.recv().unwrap(); out });
  rx.recv().unwrap(); go.send(()).unwrap();
  let mut s = String::new(); io::stdin().read_line(&mut s).unwrap(); println!("{:?} {s:?}", a.join().unwrap());
  let b = thread::spawn(|| io::stdin().lines().take(1).map(|l| l.unwrap()).collect::<Vec<_>>()); println!("{:?}", b.join().unwrap());
  let mut rest = String::new(); io::stdin().read_to_string(&mut rest).unwrap(); println!("{rest:?} {:?}", io::stdin().lock().fill_buf());
  println!("{:#?}", std::process::Command::new("false").status());
}
