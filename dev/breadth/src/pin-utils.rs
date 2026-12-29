//# pin-utils = "0.1"
use pin_utils::{pin_mut, unsafe_pinned, unsafe_unpinned};
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
struct Wrap<F> { inner: F, polls: u32 }
impl<F> Wrap<F> { unsafe_pinned!(inner: F); unsafe_unpinned!(polls: u32); }
impl<F: Future> Future for Wrap<F> {
    type Output = (F::Output, u32);
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        *self.as_mut().polls() += 1;
        let n = self.polls;
        self.inner().poll(cx).map(|v| (v, n))
    }
}
fn main() {
    let f = Wrap { inner: async { "a" }, polls: 0 };
    pin_mut!(f);
    println!("{:?}", f.poll(&mut Context::from_waker(Waker::noop())));
}
