//# tower-http = { version = "0.7", features = ["set-header", "cors", "validate-request", "map-response-body"] }
//# tower = { version = "0.5", features = ["util"] }
//# http = "1"
//# futures = "0.3"
use http::{header, HeaderValue, Method, Request, Response};
use std::convert::Infallible;
use tower::{service_fn, ServiceBuilder, ServiceExt};
use tower_http::{cors::CorsLayer, set_header::SetResponseHeaderLayer};
fn main() {
    let svc = ServiceBuilder::new()
        .layer(CorsLayer::new().allow_origin(HeaderValue::from_static("http://a.org")).allow_methods([Method::GET]))
        .layer(SetResponseHeaderLayer::if_not_present(header::SERVER, HeaderValue::from_static("me")))
        .service(service_fn(|r: Request<String>| async move { Ok::<_, Infallible>(Response::new(r.into_body() + "!")) }));
    futures::executor::block_on(async {
        let r = svc.clone().oneshot(Request::new("hi".to_string())).await.unwrap();
        println!("{:?} {:?} {:?}", r.headers()["server"], r.headers()["access-control-allow-origin"], r.body());
        let r = svc.oneshot(Request::options("/").body(String::new()).unwrap()).await.unwrap();
        println!("{:?} {:?}", r.headers().get("access-control-allow-methods"), r.body());
    });
}
