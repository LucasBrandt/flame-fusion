//# try-lock = "0.2"
use try_lock::TryLock;
fn main() {
    let lock = TryLock::new(vec![1]);
    if let Some(mut l) = lock.try_lock() {
        l.push(2);
        println!("{:?} {}", *l, lock.try_lock().is_none());
    }
    println!("{:?} {:?}", lock.try_lock().map(|l| l.len()), lock.into_inner());
}
