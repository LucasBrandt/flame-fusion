//# http-body-util = "0.1"
//# bytes = "1"
//# futures = "0.3"
//# hyper = "1"
use bytes::Bytes;
use futures::executor::block_on;
use http_body_util::{BodyExt, Empty, Full, Limited, StreamBody};
use hyper::body::Frame;
fn main() {
    block_on(async {
        println!("{:?}", Full::new(Bytes::from("abc")).collect().await.unwrap().to_bytes());
        println!("{:?}", Empty::<Bytes>::new().boxed().frame().await.is_none());
        let s = StreamBody::new(futures::stream::iter([Ok::<_, String>(Frame::data(Bytes::from("x"))), Ok(Frame::data(Bytes::from("yz")))]));
        println!("{:?}", s.map_err(|e| e.len()).collect().await.unwrap().to_bytes());
        println!("{}", Limited::new(Full::new(Bytes::from("abcdef")), 3).collect().await.unwrap_err());
    });
}
