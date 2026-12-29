//# event-listener = "5"
use event_listener::{Event, Listener};
use std::sync::{atomic::{AtomicBool, Ordering}, Arc};
use std::time::Duration;
fn main() {
    let flag = Arc::new((AtomicBool::new(false), Event::new()));
    let f = flag.clone();
    let t = std::thread::spawn(move || { f.0.store(true, Ordering::SeqCst); f.1.notify(usize::MAX); });
    loop {
        if flag.0.load(Ordering::SeqCst) { break }
        let l = flag.1.listen();
        if flag.0.load(Ordering::SeqCst) { break }
        l.wait();
    }
    t.join().unwrap();
    let e = Event::new();
    let (a, b) = (e.listen(), e.listen());
    println!("{} {}", e.notify(1), e.total_listeners());
    a.wait();
    println!("{:?}", b.wait_timeout(Duration::from_millis(2)).is_none());
}
