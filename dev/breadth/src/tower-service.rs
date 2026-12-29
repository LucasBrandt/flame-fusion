//# tower-service = "0.3"
use std::future::{ready, Future, Ready};
use std::pin::{pin, Pin};
use std::task::{Context, Poll, Waker};
use tower_service::Service;
struct Hello;
impl Service<String> for Hello {
    type Response = String;
    type Error = ();
    type Future = Ready<Result<String, ()>>;
    fn poll_ready(&mut self, _: &mut Context<'_>) -> Poll<Result<(), ()>> { Poll::Ready(Ok(())) }
    fn call(&mut self, name: String) -> Self::Future { ready(Ok(format!("hello {name}"))) }
}
struct Loud<S>(S);
impl<S: Service<String, Response = String>> Service<String> for Loud<S> where S::Future: 'static {
    type Response = usize;
    type Error = S::Error;
    type Future = Pin<Box<dyn Future<Output = Result<usize, S::Error>>>>;
    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), S::Error>> { self.0.poll_ready(cx) }
    fn call(&mut self, name: String) -> Self::Future {
        let f = self.0.call(name.to_uppercase());
        Box::pin(async move { f.await.map(|s| s.len()) })
    }
}
fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    let mut s = Loud(Hello);
    println!("{:?}", s.poll_ready(&mut cx));
    println!("{:?} {:?}", pin!(s.call("bob".into())).poll(&mut cx), pin!((&mut Hello).call("x".into())).poll(&mut cx));
}
