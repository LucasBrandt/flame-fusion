//# crossbeam-channel = "0.5"
use crossbeam_channel::{after, bounded, never, select, tick, unbounded, RecvTimeoutError};
use std::time::Duration;
fn main() {
    let (s, r) = unbounded();
    let t = std::thread::spawn(move || for i in 0..3 { s.send(i).unwrap() });
    println!("{:?}", r.iter().collect::<Vec<_>>());
    t.join().unwrap();
    println!("{:?}", r.recv());
    let (s, r) = bounded(1);
    println!("{:?} {:?} {:?}", s.try_send(1), s.try_send(2), r.len());
    println!("{:?} {}", r.recv(), r.recv_timeout(Duration::from_millis(2)) == Err(RecvTimeoutError::Timeout));
    select! { recv(r) -> m => println!("{m:?}"), recv(after(Duration::from_millis(5))) -> _ => println!("timed out"), recv(never::<()>()) -> _ => unreachable!() }
    println!("{}", tick(Duration::from_millis(1)).recv().is_ok());
}
