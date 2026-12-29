//# futures-core = "0.3"
use futures_core::{ready, stream::Stream, FusedStream};
use std::pin::{pin, Pin};
use std::task::{Context, Poll, Waker};
struct Count(u32);
impl Stream for Count {
    type Item = u32;
    fn poll_next(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Option<u32>> {
        self.0 += 1;
        Poll::Ready((self.0 < 4).then_some(self.0))
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(3))
    }
}
impl FusedStream for Count {
    fn is_terminated(&self) -> bool {
        self.0 >= 4
    }
}
fn sum<S: Stream<Item = u32> + ?Sized>(mut s: Pin<&mut S>, cx: &mut Context<'_>) -> Poll<u32> {
    let mut n = 0;
    while let Some(x) = ready!(s.as_mut().poll_next(cx)) {
        n += x;
    }
    Poll::Ready(n)
}
fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    let mut s = pin!(Count(0));
    println!("{:?} {}", s.size_hint(), s.is_terminated());
    println!("{:?} {}", sum(s.as_mut(), &mut cx), s.is_terminated());
    let mut b: Pin<Box<dyn Stream<Item = u32>>> = Box::pin(Count(1));
    println!("{:?}", sum(b.as_mut(), &mut cx));
}
