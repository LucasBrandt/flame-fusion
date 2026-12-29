//# futures-executor = "0.3"
//# futures-util = { version = "0.3", features = ["channel"] }
use futures_executor::{block_on, block_on_stream, LocalPool};
use futures_util::{stream, task::LocalSpawnExt};
use std::cell::RefCell;
use std::rc::Rc;
fn main() {
    println!("{}", block_on(async { 1 + 1 }));
    println!("{:?}", block_on_stream(stream::iter(0..3)).map(|x| x * 2).collect::<Vec<_>>());
    let mut pool = LocalPool::new();
    let log = Rc::new(RefCell::new(vec![]));
    for i in 0..3 {
        let log = log.clone();
        pool.spawner().spawn_local(async move { log.borrow_mut().push(i) }).unwrap();
    }
    println!("{}", pool.try_run_one());
    pool.run();
    println!("{:?}", log.borrow());
    println!("{}", pool.run_until(async { "end" }));
}
