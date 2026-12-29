//# tokio = { version = "1", features = ["rt", "macros", "sync", "time"] }
use tokio::sync::{mpsc, oneshot, Mutex};
use std::sync::Arc;
use std::time::Duration;
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let (tx, mut rx) = mpsc::channel(4);
    for i in 0..3 {
        let tx = tx.clone();
        tokio::spawn(async move { tx.send(i * 10).await.unwrap() });
    }
    drop(tx);
    let mut got = vec![];
    while let Some(x) = rx.recv().await {
        got.push(x);
    }
    println!("{got:?}");
    let (a, b) = oneshot::channel();
    let h = tokio::spawn(async move { b.await.unwrap() + 1 });
    a.send(41).unwrap();
    println!("{:?}", h.await.unwrap());
    let m = Arc::new(Mutex::new(0));
    let (x, y) = tokio::join!(async { *m.lock().await += 1; 1 }, async { *m.lock().await += 2; 2 });
    println!("{x} {y} {}", m.lock().await);
    println!("{:?}", tokio::time::timeout(Duration::from_millis(5), std::future::pending::<()>()).await.is_err());
    tokio::select! {
        _ = tokio::time::sleep(Duration::from_millis(50)) => println!("late"),
        v = async { 7 } => println!("{v}"),
    }
}
