use std::future::Future;
use std::pin::pin;
use std::task::{Context, Waker};
#[track_caller]
async fn gone(n: Option<u8>) -> u8 {
    if n == Some(0) { at(); }
    n.unwrap()
}
#[track_caller]
fn at() { println!("{}", std::panic::Location::caller()); }
struct S;
impl S {
    #[track_caller]
    async fn gone(&self) { panic!("{}", std::panic::Location::caller().line()); }
}
async fn outer(k: u8) {
    println!("{}", gone(Some(k)).await);
    if k > 0 { S.gone().await; } else { gone(None).await; }
}
fn main() {
    for k in 0..2 {
        let r = std::panic::catch_unwind(|| { let _ = pin!(outer(k)).poll(&mut Context::from_waker(Waker::noop())); });
        println!("{}", r.is_err());
    }
}
