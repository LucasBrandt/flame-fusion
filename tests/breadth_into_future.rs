use std::future::{Future, IntoFuture, Ready, ready};
struct Mine(i32);
impl IntoFuture for Mine { type Output = i32; type IntoFuture = Ready<i32>; fn into_future(self) -> Ready<i32> { ready(self.0) } }
fn gen<F: IntoFuture>(f: F) -> F::IntoFuture { f.into_future() }
fn poll<F: Future + Unpin>(mut f: F) -> std::task::Poll<F::Output> { std::pin::Pin::new(&mut f).poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) }
fn main() {
    println!("{:?}", poll(Box::pin(async { 5 }.into_future())));
    println!("{:?}", poll(Mine(3).into_future()));
    println!("{:?} {:?}", poll(gen(Mine(4))), poll(gen(ready('x'))));
}
