use std::fmt;
use std::pin::Pin;
use std::task::{Context, Poll};

#[derive(Debug, Clone)]
pub struct Ready<T>(Option<T>);

pub fn ready<T>(value: T) -> Ready<T> {
    Ready(Some(value))
}

impl<T> Ready<T> {
    #[at("core/src/future/ready.rs:46:16")]
    pub fn into_inner(self) -> T {
        self.0.expect("`into_inner()` should not be called on `Ready` after completion")
    }
}

impl<T> Future for Ready<T> {
    type Output = T;
    #[at("core/src/future/ready.rs:23:35")]
    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<T> {
        Poll::Ready(self.0.take().expect("`Ready` should not be polled after completion"))
    }
}

pub struct Pending<T> {
    nothing: PhantomData<T>,
}

pub fn pending<T>() -> Pending<T> {
    Pending { nothing: PhantomData }
}

impl<T> Future for Pending<T> {
    type Output = T;
    fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<T> {
        Poll::Pending
    }
}

impl<T> Clone for Pending<T> {
    fn clone(&self) -> Pending<T> {
        pending()
    }
}

impl<T> fmt::Debug for Pending<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Pending")
    }
}

pub struct PollFn<T, F> {
    f: F,
    nothing: PhantomData<T>,
}

pub fn poll_fn<T, F: FnMut(&mut Context<'_>) -> Poll<T>>(f: F) -> PollFn<T, F> {
    PollFn { f, nothing: PhantomData }
}

impl<T, F: FnMut(&mut Context<'_>) -> Poll<T>> Future for PollFn<T, F> {
    type Output = T;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        (self.f)(cx)
    }
}

impl<T, F> fmt::Debug for PollFn<T, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PollFn")
    }
}
