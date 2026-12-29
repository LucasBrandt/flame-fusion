//# http-body = "1"
//# bytes = "1"
use bytes::Bytes;
use http_body::{Body, Frame, SizeHint};
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
struct Two(u8);
impl Body for Two {
    type Data = Bytes;
    type Error = String;
    fn poll_frame(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Option<Result<Frame<Bytes>, String>>> {
        self.0 += 1;
        Poll::Ready(match self.0 {
            1 => Some(Ok(Frame::data(Bytes::from_static(b"one")))),
            2 => Some(Err("broken".to_string())),
            _ => None,
        })
    }
    fn is_end_stream(&self) -> bool {
        self.0 > 2
    }
    fn size_hint(&self) -> SizeHint {
        SizeHint::with_exact(3)
    }
}
fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    let mut b: Pin<Box<dyn Body<Data = Bytes, Error = String>>> = Box::pin(Two(0));
    println!("{:?} {:?}", b.size_hint().exact(), b.is_end_stream());
    while let Poll::Ready(Some(f)) = b.as_mut().poll_frame(&mut cx) {
        println!("{:?}", f.map(|f| f.into_data().unwrap()));
    }
    println!("{} {:?}", b.is_end_stream(), Body::size_hint(&"abc".to_string()));
}
