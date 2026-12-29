//# futures-io = "0.3"
use futures_io::{AsyncBufRead, AsyncRead, AsyncWrite, IoSlice};
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
struct Up(Vec<u8>);
impl AsyncWrite for Up {
    fn poll_write(mut self: Pin<&mut Self>, _: &mut Context<'_>, b: &[u8]) -> Poll<std::io::Result<usize>> {
        self.0.extend(b.iter().map(|c| c.to_ascii_uppercase()));
        Poll::Ready(Ok(b.len()))
    }
    fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> { Poll::Ready(Ok(())) }
    fn poll_close(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> { Poll::Ready(Ok(())) }
}
fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    let mut src: &[u8] = b"hello";
    let mut buf = [0; 3];
    println!("{:?} {buf:?}", Pin::new(&mut src).poll_read(&mut cx, &mut buf).map(|r| r.unwrap()));
    println!("{:?}", Pin::new(&mut src).poll_fill_buf(&mut cx).map(|r| r.unwrap().to_vec()));
    let mut up = Up(vec![]);
    let bufs = [IoSlice::new(b""), IoSlice::new(b"abc")];
    println!("{:?}", Pin::new(&mut up).poll_write_vectored(&mut cx, &bufs).map(|r| r.unwrap()));
    println!("{:?}", String::from_utf8(up.0));
}
