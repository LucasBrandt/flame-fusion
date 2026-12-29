//# thread_local = "1"
use std::cell::Cell;
use std::sync::Arc;
use thread_local::ThreadLocal;
fn main() {
    let tls = Arc::new(ThreadLocal::new());
    let mut threads = vec![];
    for i in 0..5 {
        let tls2 = tls.clone();
        threads.push(std::thread::spawn(move || {
            let cell = tls2.get_or(|| Cell::new(i));
            cell.set(cell.get() + 1);
        }));
    }
    for t in threads {
        t.join().unwrap();
    }
    let tls = Arc::try_unwrap(tls).unwrap();
    println!("{}", tls.into_iter().fold(0, |x, y| x + y.get()));
    let t = ThreadLocal::new();
    println!("{} {:?}", t.get_or(|| 5), t.get());
}
