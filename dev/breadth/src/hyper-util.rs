//# hyper-util = { version = "0.1", features = ["service", "tokio", "client-legacy", "http1"] }
//# tokio = { version = "1", features = ["rt", "macros"] }
//# hyper = "1"
//# tower = { version = "0.5", features = ["util"] }
use hyper::service::Service;
use hyper_util::{client::legacy::connect::HttpConnector, rt::TokioExecutor, service::TowerToHyperService};
use hyper::rt::Executor;
use std::convert::Infallible;
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let svc = TowerToHyperService::new(tower::service_fn(|x: i32| async move { Ok::<_, Infallible>(x + 1) }));
    println!("{:?}", svc.call(4).await);
    let (tx, rx) = tokio::sync::oneshot::channel();
    TokioExecutor::new().execute(async move { tx.send("ran").unwrap() });
    println!("{:?}", rx.await);
    let mut c = HttpConnector::new();
    c.enforce_http(true);
    println!("{}", tower::ServiceExt::oneshot(c, "https://x.org".parse().unwrap()).await.unwrap_err());
}
