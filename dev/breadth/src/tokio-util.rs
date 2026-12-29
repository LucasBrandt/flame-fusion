//# tokio-util = { version = "0.7", features = ["codec"] }
//# bytes = "1"
//# tokio = { version = "1", features = ["rt", "macros"] }
use bytes::BytesMut;
use tokio_util::codec::{Decoder, Encoder, LengthDelimitedCodec, LinesCodec};
use tokio_util::sync::CancellationToken;
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let mut buf = BytesMut::from("one\r\ntwo\nthr");
    let mut c = LinesCodec::new();
    while let Some(l) = c.decode(&mut buf).unwrap() {
        println!("{l:?}");
    }
    println!("{:?}", c.decode_eof(&mut buf).unwrap());
    let mut out = BytesMut::new();
    LengthDelimitedCodec::new().encode(bytes::Bytes::from("hey"), &mut out).unwrap();
    println!("{out:?}");
    let token = CancellationToken::new();
    let child = token.child_token();
    let h = tokio::spawn(async move { child.cancelled().await; "stopped" });
    token.cancel();
    println!("{} {}", h.await.unwrap(), token.is_cancelled());
}
