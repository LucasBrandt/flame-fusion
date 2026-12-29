//# hyper = { version = "1", features = ["http1", "client", "server"] }
//# hyper-util = { version = "0.1", features = ["tokio"] }
//# http-body-util = "0.1"
//# tokio = { version = "1", features = ["rt", "macros", "io-util"] }
use http_body_util::{BodyExt, Full};
use hyper::{body::{Bytes, Incoming}, service::service_fn, Request, Response};
use hyper_util::rt::TokioIo;
use std::convert::Infallible;
async fn hello(req: Request<Incoming>) -> Result<Response<Full<Bytes>>, Infallible> {
    let path = req.uri().path().to_string();
    let body = req.into_body().collect().await.unwrap().to_bytes();
    Ok(Response::new(Full::new(Bytes::from(format!("{path}: {} bytes", body.len())))))
}
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let (a, b) = tokio::io::duplex(4096);
    tokio::spawn(async move { hyper::server::conn::http1::Builder::new().serve_connection(TokioIo::new(b), service_fn(hello)).await.unwrap() });
    let (mut sender, conn) = hyper::client::conn::http1::handshake(TokioIo::new(a)).await.unwrap();
    tokio::spawn(async move { conn.await.unwrap() });
    let req = Request::post("/echo").header("host", "x").body(Full::new(Bytes::from("12345"))).unwrap();
    let res = sender.send_request(req).await.unwrap();
    println!("{} {:?}", res.status(), res.headers().get("content-length"));
    println!("{:?}", res.into_body().collect().await.unwrap().to_bytes());
}
