//! Futures and streams on the little executor that comes with the crate.
use futures::channel::{mpsc, oneshot};
use futures::executor::{block_on, LocalPool};
use futures::future::{self, join_all, select, try_join_all, Either, FutureExt};
use futures::stream::{self, StreamExt, TryStreamExt};
use futures::task::LocalSpawnExt;
use futures::{join, pin_mut, try_join, SinkExt};
use std::cell::RefCell;
use std::rc::Rc;

async fn double(x: u32) -> u32 {
    x * 2
}
async fn check(x: i32) -> Result<i32, String> {
    if x < 0 { Err(format!("{x} is negative")) } else { Ok(x + 1) }
}

fn main() {
    block_on(async {
        println!("{:?}", join!(double(1), async { "two" }, future::ready(3.0)));
        println!("{:?}", try_join!(check(1), check(-5), check(-6)));
        println!("{:?}", join_all((1..4).map(double)).await);
        println!("{:?}", try_join_all(vec![check(1), check(2)]).await);
        let total = stream::iter(1..=10).filter(|x| future::ready(x % 3 == 0)).then(double).fold(0, |a, x| async move { a + x }).await;
        println!("{total}");
        let r: Result<Vec<i32>, String> = stream::iter([3, 4, -1, 5]).then(check).try_collect().await;
        println!("{r:?}");
        let mut chunks = stream::iter("abcdefg".chars()).chunks(3);
        while let Some(c) = chunks.next().await {
            println!("{}", c.into_iter().collect::<String>());
        }
        let (slow, fast) = (future::pending::<i32>(), double(21));
        pin_mut!(slow, fast);
        match select(slow, fast).await {
            Either::Left((x, _)) => println!("left {x}"),
            Either::Right((x, _)) => println!("right {x}"),
        }
        println!("{:?}", double(4).map(|x| x + 1).then(double).now_or_never());
        println!("{:?}", stream::iter(0..6).map(double).buffer_unordered(2).collect::<Vec<_>>().await);
    });
    let mut pool = LocalPool::new();
    let spawner = pool.spawner();
    let log = Rc::new(RefCell::new(vec![]));
    let (mut tx, mut rx) = mpsc::channel(1);
    let (done, wait) = oneshot::channel();
    let out = log.clone();
    spawner.spawn_local(async move {
        for i in 0..4 {
            tx.send(i).await.unwrap();
            out.borrow_mut().push(format!("sent {i}"));
        }
        done.send("finished").unwrap();
    }).unwrap();
    let out = log.clone();
    spawner.spawn_local(async move {
        while let Some(i) = rx.next().await {
            out.borrow_mut().push(format!("got {i}"));
        }
    }).unwrap();
    println!("{:?}", pool.run_until(wait));
    pool.run();
    let log = log.borrow();
    println!("{} {}", log.iter().filter(|l| l.starts_with("got")).count(), log[0]);
}
