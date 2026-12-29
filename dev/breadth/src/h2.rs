//# h2 = "0.4"
//# http = "1"
//# bytes = "1"
//# tokio = { version = "1", features = ["rt", "macros", "io-util"] }
use bytes::Bytes;
use http::{Request, Response};
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let (a, b) = tokio::io::duplex(65536);
    tokio::spawn(async move {
        let mut conn = h2::server::handshake(b).await.unwrap();
        while let Some(r) = conn.accept().await {
            let (req, mut respond) = r.unwrap();
            println!("server got {} {}", req.method(), req.uri().path());
            let mut send = respond.send_response(Response::new(()), false).unwrap();
            send.send_data(Bytes::from_static(b"hi there"), true).unwrap();
        }
    });
    let (h2, connection) = h2::client::handshake(a).await.unwrap();
    tokio::spawn(async move { connection.await.unwrap() });
    let mut h2 = h2.ready().await.unwrap();
    let (response, _) = h2.send_request(Request::get("https://x.org/p").body(()).unwrap(), true).unwrap();
    let (head, mut body) = response.await.unwrap().into_parts();
    println!("{:?}", head.status);
    while let Some(chunk) = body.data().await {
        println!("{:?}", chunk.unwrap());
    }
}
