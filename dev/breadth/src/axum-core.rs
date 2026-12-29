//# axum-core = "0.5"
//# futures = "0.3"
//# http = "1"
use axum_core::{body::Body, extract::{FromRequest, FromRequestParts, Request}, response::{IntoResponse, Response}};
use http::{header, request::Parts, StatusCode};
struct Agent(String);
impl<S: Sync> FromRequestParts<S> for Agent {
    type Rejection = (StatusCode, &'static str);
    async fn from_request_parts(p: &mut Parts, _: &S) -> Result<Self, Self::Rejection> {
        p.headers.get(header::USER_AGENT).and_then(|v| v.to_str().ok()).map(|s| Agent(s.into())).ok_or((StatusCode::BAD_REQUEST, "no agent"))
    }
}
enum E { Bad }
impl IntoResponse for E { fn into_response(self) -> Response { (StatusCode::IM_A_TEAPOT, [("x-a", "b")], "bad").into_response() } }
fn main() {
    futures::executor::block_on(async {
        let r = Request::builder().header("user-agent", "me").body(Body::from("body")).unwrap();
        println!("{}", Agent::from_request(r, &()).await.map(|a| a.0).unwrap());
        println!("{}", Agent::from_request(Request::new(Body::empty()), &()).await.err().unwrap().into_response().status());
        println!("{:?}", String::from_request(Request::new(Body::from("text")), &()).await.unwrap());
        let r = Err::<(), _>(E::Bad).into_response();
        println!("{} {:?}", r.status(), r.headers());
    });
}
