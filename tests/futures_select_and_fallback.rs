// The first of two futures, and what is left of the other: a &mut to a future has its output, and an Either is a future around ever more &mut.
use std::future::Future;
use std::pin::{pin, Pin};
use std::task::{Context, Poll, Waker};
use std::time::Duration;
enum Either<A, B> { Left(A), Right(B) }
struct Select<A, B> { inner: Option<(A, B)> }
fn select<A: Future + Unpin, B: Future + Unpin>(a: A, b: B) -> Select<A, B> { Select { inner: Some((a, b)) } }
impl<A: Future + Unpin, B: Future + Unpin> Future for Select<A, B> {
    type Output = Either<(A::Output, B), (B::Output, A)>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let (a, b) = self.inner.as_mut().expect("twice");
        if let Poll::Ready(v) = Pin::new(a).poll(cx) { return Poll::Ready(Either::Left((v, self.inner.take().unwrap().1))); }
        if let Poll::Ready(v) = Pin::new(b).poll(cx) { return Poll::Ready(Either::Right((v, self.inner.take().unwrap().0))); }
        Poll::Pending
    }
}
impl<A, B> Either<A, B> {
    fn as_pin_mut(self: Pin<&mut Self>) -> Either<Pin<&mut A>, Pin<&mut B>> {
        unsafe { match self.get_unchecked_mut() { Self::Left(x) => Either::Left(Pin::new_unchecked(x)), Self::Right(x) => Either::Right(Pin::new_unchecked(x)) } }
    }
}
impl<A, B, T> Either<(T, A), (T, B)> {
    fn factor_first(self) -> (T, Either<A, B>) {
        match self { Self::Left((x, a)) => (x, Either::Left(a)), Self::Right((x, b)) => (x, Either::Right(b)) }
    }
}
impl<A: Future, B: Future<Output = A::Output>> Future for Either<A, B> {
    type Output = A::Output;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        match self.as_pin_mut() { Either::Left(x) => x.poll(cx), Either::Right(x) => x.poll(cx) }
    }
}
struct After(u32);
impl Future for After {
    type Output = ();
    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> { if self.0 == 0 { return Poll::Ready(()); } self.0 -= 1; Poll::Pending }
}
struct Remote(Vec<Result<u8, String>>, u32);
impl Remote {
    async fn connect(&mut self, _config: &Duration) -> Result<u8, String> {
        let mut err = None;
        for a in &self.0 { After(self.1).await; match a { Ok(n) => return Ok(*n), Err(e) => err = Some(e.clone()) } }
        Err(err.unwrap_or("none".to_string()))
    }
}
struct Fallback { delay: After, remote: Remote }
async fn connect(mut preferred: Remote, fallback: Option<Fallback>, config: &Duration) -> Result<u8, String> {
    match fallback {
        None => preferred.connect(config).await,
        Some(mut fallback) => {
            let preferred_fut = pin!(preferred.connect(config));
            let fallback_fut = pin!(fallback.remote.connect(config));
            let fallback_delay = pin!(fallback.delay);
            let (result, future) = match select(preferred_fut, fallback_delay).await {
                Either::Left((result, _delay)) => (result, Either::Right(fallback_fut)),
                Either::Right(((), preferred_fut)) => select(preferred_fut, fallback_fut).await.factor_first(),
            };
            if result.is_err() { future.await } else { result }
        }
    }
}
fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    let bad = |n: u32| Remote(vec![Err("a".into()), Err("b".into())], n);
    let good = |x, n| Remote(vec![Err("c".into()), Ok(x)], n);
    for (a, b, d) in [(good(1, 2), good(2, 1), 1), (bad(1), good(3, 4), 9), (bad(5), bad(1), 0), (good(4, 1), bad(1), 7), (bad(1), good(5, 9), 1)] {
        let mut f = pin!(connect(a, Some(Fallback { delay: After(d), remote: b }), &Duration::ZERO));
        let mut n = 0;
        let r = loop { n += 1; if let Poll::Ready(r) = f.as_mut().poll(&mut cx) { break r; } };
        println!("{n} {r:?}");
    }
}
