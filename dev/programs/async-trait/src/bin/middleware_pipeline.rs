//! Default methods, generics, lifetimes and a recursive middleware chain.
use async_trait::async_trait;
use std::fmt::Debug;
use std::future::Future;
use std::task::{Context, Poll, Waker};

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let mut cx = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            return value;
        }
    }
}

struct Request { path: String, headers: Vec<(String, String)> }

#[derive(Debug, PartialEq)]
struct Response { status: u16, body: String }

#[async_trait]
trait Middleware: Send + Sync {
    fn name(&self) -> &str;
    /// Called before the handler; the default lets everything through.
    async fn before(&self, _request: &mut Request) -> Result<(), Response> {
        Ok(())
    }
    async fn handle(&self, mut request: Request, next: Next<'_>) -> Response {
        if let Err(early) = self.before(&mut request).await {
            println!("    [{}] short circuit {}", self.name(), early.status);
            return early;
        }
        next.run(request).await
    }
}
#[async_trait]
trait Handler: Send + Sync {
    async fn call(&self, request: Request) -> Response;
}

/// Every async fn of the right shape is a handler.
#[async_trait]
impl<F: Fn(Request) -> Fut + Send + Sync, Fut: Future<Output = Response> + Send + 'static> Handler for F {
    async fn call(&self, request: Request) -> Response {
        self(request).await
    }
}

struct Next<'a> { rest: &'a [Box<dyn Middleware>], endpoint: &'a dyn Handler }

impl<'a> Next<'a> {
    async fn run(self, request: Request) -> Response {
        match self.rest.split_first() {
            Some((first, rest)) => first.handle(request, Next { rest, ..self }).await,
            None => self.endpoint.call(request).await,
        }
    }
}

struct Logger;
struct Auth<const N: usize>([&'static str; N]);
struct Header<K, V>(K, V);

#[async_trait]
impl Middleware for Logger {
    fn name(&self) -> &str { "logger" }
    async fn handle(&self, request: Request, next: Next<'_>) -> Response {
        println!("--> {}", request.path);
        let response = next.run(request).await;
        println!("<-- {} ({} bytes)", response.status, response.body.len());
        response
    }
}

#[async_trait]
impl<const N: usize> Middleware for Auth<N> {
    fn name(&self) -> &str { "auth" }
    async fn before(&self, request: &mut Request) -> Result<(), Response> {
        match request.path.strip_prefix("/~").and_then(|p| p.split('/').next()) {
            Some(u) if !self.0.contains(&u) => Err(Response { status: 403, body: format!("no access for {u}") }),
            _ => Ok(()),
        }
    }
}

#[async_trait]
impl<K: AsRef<str> + Send + Sync, V: Debug + Send + Sync> Middleware for Header<K, V> {
    fn name(&self) -> &str { self.0.as_ref() }
    async fn before(&self, request: &mut Request) -> Result<(), Response> {
        request.headers.push((self.name().to_lowercase(), format!("{:?}", self.1)));
        Ok(())
    }
}

async fn endpoint(request: Request) -> Response {
    let headers: Vec<_> = request.headers.iter().map(|(k, v)| [&k[..], v].join("=")).collect();
    assert!(request.path != "/crash", "endpoint crashed with {} headers", headers.len());
    Response { status: if request.path == "/" { 200 } else { 404 }, body: headers.join("&") }
}

fn main() {
    let chain: Vec<Box<dyn Middleware>> =
        vec![Box::new(Logger), Box::new(Header("X-Trace", 17)), Box::new(Auth(["ann", "bob"])), Box::new(Header(String::from("Accept"), Some("text")))];
    println!("{}", chain.iter().map(|m| m.name()).collect::<Vec<_>>().join(" > "));
    for path in ["/", "/~ann/x", "/~eve/x", "/crash"] {
        let next = Next { rest: &chain, endpoint: &endpoint };
        println!("{:?}", block_on(next.run(Request { path: path.into(), headers: vec![] })));
    }
}
