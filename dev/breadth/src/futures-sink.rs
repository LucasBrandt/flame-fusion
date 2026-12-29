//# futures-sink = "0.3"
use futures_sink::Sink;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
struct Log(Vec<String>);
impl Sink<i32> for Log {
    type Error = std::fmt::Error;
    fn poll_ready(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }
    fn start_send(mut self: Pin<&mut Self>, item: i32) -> Result<(), Self::Error> {
        self.0.push(item.to_string());
        Ok(())
    }
    fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }
    fn poll_close(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.poll_flush(cx)
    }
}
fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    let mut log = Log(vec![]);
    let mut s: Pin<&mut (dyn Sink<i32, Error = std::fmt::Error> + Unpin)> = Pin::new(&mut log);
    println!("{:?}", s.as_mut().poll_ready(&mut cx));
    s.as_mut().start_send(5).unwrap();
    println!("{:?} {:?}", s.as_mut().poll_close(&mut cx), log.0);
    let mut v = vec!['a'];
    Pin::new(&mut v).start_send('b').unwrap();
    println!("{v:?}");
}
