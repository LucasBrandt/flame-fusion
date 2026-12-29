//# futures-channel = { version = "0.3", features = ["sink"] }
//# futures = "0.3"
use futures::{executor::block_on, SinkExt, StreamExt};
use futures_channel::{mpsc, oneshot};
fn main() {
    let (tx, mut rx) = mpsc::unbounded();
    let t = std::thread::spawn(move || {
        for i in 0..3 {
            tx.unbounded_send(i).unwrap();
        }
    });
    t.join().unwrap();
    block_on(async {
        while let Some(x) = rx.next().await {
            println!("{x}");
        }
        let (mut tx, rx) = mpsc::channel::<i32>(1);
        let (a, b) = futures::join!(async move { tx.send(1).await.unwrap(); tx.send(2).await.is_ok() }, rx.collect::<Vec<_>>());
        println!("{a} {b:?}");
        let (tx, rx) = oneshot::channel::<u8>();
        drop(tx);
        println!("{:?}", rx.await);
    });
}
