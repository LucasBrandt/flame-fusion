mod support { pub use std::future::{Future, IntoFuture}; pub use std::pin::Pin; pub use std::ops::AddAssign; pub use std::iter::IntoIterator; }
use std::future::IntoFuture;
fn main() {
    let f = async { 5 };
    let mut g = Box::pin(support::IntoFuture::into_future(f));
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    println!("{:?}", support::Future::poll(g.as_mut(), &mut cx));
    let mut h = Box::pin(IntoFuture::into_future(async { 6 }));
    println!("{:?}", std::future::Future::poll(h.as_mut(), &mut cx));
    println!("{:?}", support::IntoIterator::into_iter(vec![1]).next());
}
