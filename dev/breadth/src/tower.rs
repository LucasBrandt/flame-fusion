//# tower = { version = "0.5", features = ["util", "limit", "load-shed"] }
//# futures = "0.3"
use futures::executor::block_on;
use std::convert::Infallible;
use tower::{service_fn, BoxError, Service, ServiceBuilder, ServiceExt};
fn main() {
    block_on(async {
        let mut svc = ServiceBuilder::new()
            .map_request(|s: &str| s.len())
            .map_response(|n: usize| format!("<{n}>"))
            .service(service_fn(|n: usize| async move { Ok::<_, Infallible>(n * 2) }));
        println!("{:?}", svc.ready().await.unwrap().call("hello").await);
        let shed = ServiceBuilder::new().load_shed().concurrency_limit(1).service(service_fn(|x: i32| async move { if x > 0 { Ok(x) } else { Err(BoxError::from("neg")) } }));
        println!("{:?}", shed.clone().oneshot(3).await);
        println!("{}", shed.oneshot(-3).await.unwrap_err());
        let b = svc.boxed();
        println!("{:?}", b.oneshot("ab").await);
    });
}
