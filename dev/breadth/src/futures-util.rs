//# futures-util = { version = "0.3", features = ["sink"] }
//# futures-sink = "0.3"
//# futures-executor = "0.3"
use futures_util::{future, join, pin_mut, stream, FutureExt, SinkExt, StreamExt, TryStreamExt};
async fn double(x: i32) -> i32 {
    x * 2
}
fn main() {
    futures_executor::block_on(async {
        let v: Vec<i32> = stream::iter(1..=5).then(double).filter(|x| future::ready(x % 4 != 0)).collect().await;
        println!("{v:?}");
        println!("{:?}", join!(double(1), double(2).map(|x| x + 1)));
        println!("{:?}", future::join_all((0..3).map(double)).await);
        let s = stream::iter([Ok(1), Err("bad"), Ok(3)]);
        println!("{:?}", s.try_fold(0, |a, x| async move { Ok(a + x) }).await);
        let b = stream::iter(0..6).map(double).buffer_unordered(2).fold(0, |a, x| future::ready(a + x));
        pin_mut!(b);
        println!("{}", b.await);
        let mut out: Vec<i32> = Vec::new();
        out.send(9).await.unwrap();
        println!("{out:?} {:?}", stream::iter(0..7).chunks(3).collect::<Vec<_>>().await);
    });
}
