// Nothing else mentions what this one needs of std.
use std::sync::mpsc;
use std::time::Duration;
pub fn hello() {
    let (tx, rx) = mpsc::channel();
    tx.send(Duration::from_millis(1500)).unwrap();
    println!("{:?} {}", rx.recv().unwrap(), module_path!());
}
