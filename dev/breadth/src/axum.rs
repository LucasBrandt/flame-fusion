//# axum = { version = "0.8", default-features = false, features = ["json", "query"] }
//# tower = { version = "0.5", features = ["util"] }
//# tokio = { version = "1", features = ["rt", "macros"] }
//# serde = { version = "1", features = ["derive"] }
use axum::{body::{to_bytes, Body}, extract::{Path, Query, State}, http::{Request, StatusCode}, routing::{get, post}, Json, Router};
use serde::{Deserialize, Serialize};
use tower::ServiceExt;
#[derive(Deserialize)]
struct CreateUser { username: String }
#[derive(Serialize)]
struct User { id: u64, username: String }
async fn create_user(Json(p): Json<CreateUser>) -> (StatusCode, Json<User>) { (StatusCode::CREATED, Json(User { id: 1337, username: p.username })) }
async fn item(State(s): State<&'static str>, Path(id): Path<u32>, Query(q): Query<Vec<(String, String)>>) -> String { format!("{s} {id} {q:?}") }
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let app = Router::new().route("/", get(|| async { "Hello, World!" })).route("/users", post(create_user)).route("/item/{id}", get(item)).with_state("st");
    for r in [Request::get("/").body(Body::empty()), Request::get("/item/7?a=b").body(Body::empty()), Request::get("/item/x").body(Body::empty()),
              Request::post("/users").header("content-type", "application/json").body(Body::from("{\"username\":\"ann\"}")), Request::get("/no").body(Body::empty())] {
        let r = app.clone().oneshot(r.unwrap()).await.unwrap();
        println!("{} {:?}", r.status(), to_bytes(r.into_body(), 1000).await.unwrap());
    }
}
