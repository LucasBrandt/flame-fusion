//# http = "1"
use http::{header, HeaderMap, HeaderValue, Method, Request, Response, StatusCode, Uri};
fn main() {
    let request = Request::builder().method("POST").uri("https://www.rust-lang.org/a/b?x=1").header("User-Agent", "awesome/1.0").body("hello").unwrap();
    println!("{:?}", request);
    println!("{} {:?} {:?}", request.uri().path(), request.uri().query(), request.headers().get(header::USER_AGENT));
    let response = Response::builder().status(StatusCode::NOT_FOUND).header("Foo", "Bar").body(()).unwrap();
    println!("{} {:?}", response.status(), response.headers()["foo"]);
    let uri: Uri = "http://user@example.com:8080/".parse().unwrap();
    println!("{:?} {:?} {}", uri.host(), uri.port_u16(), uri);
    let mut h = HeaderMap::new();
    h.insert(header::HOST, HeaderValue::from_static("a"));
    h.append(header::ACCEPT, "b".parse().unwrap());
    h.append(header::ACCEPT, "c".parse().unwrap());
    println!("{} {:?}", h.len(), h.get_all("accept").iter().collect::<Vec<_>>());
    println!("{:?}", h.remove("host"));
    println!("{:?} {}", Method::from_bytes(b"PATCH"), Method::GET.is_safe());
    println!("{:?}", "a b".parse::<Uri>().map_err(|e| e.to_string()));
}
