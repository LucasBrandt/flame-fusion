//# tokio-stream = { version = "0.1", features = ["sync"] }
//# tokio = { version = "1", features = ["rt", "macros", "sync", "time"] }
use tokio_stream::{wrappers::ReceiverStream, StreamExt, StreamMap};
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let mut s = tokio_stream::iter([0, 1, 2, 3]).filter(|x| x % 2 == 1).map(|x| x * 10);
    while let Some(v) = s.next().await { println!("GOT = {v}") }
    let (tx, rx) = tokio::sync::mpsc::channel(2);
    tokio::spawn(async move { for i in 0..3 { tx.send(i).await.unwrap() } });
    println!("{:?}", ReceiverStream::new(rx).collect::<Vec<i32>>().await);
    let mut m = StreamMap::new();
    m.insert("a", tokio_stream::iter([1]));
    println!("{:?} {:?}", m.next().await, m.next().await);
    println!("{:?}", tokio_stream::iter([1, 2]).merge(tokio_stream::once(5)).fold(0, |a, b| a + b).await);
}
