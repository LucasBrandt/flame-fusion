use std::any::type_name;
use std::convert::Infallible;
trait Once<A> { type Output; fn run(self, a: A) -> Self::Output; }
impl<T: FnOnce(A) -> R, A, R> Once<A> for T { type Output = R; fn run(self, a: A) -> R { self(a) } }
trait Fut { type Output; fn get(self) -> Self::Output; }
struct Ready<T>(T);
impl<T> Fut for Ready<T> { type Output = T; fn get(self) -> T { self.0 } }
struct Map<F, G>(F, G);
impl<F: Fut, G, T> Fut for Map<F, G> where G: Once<F::Output, Output = T> { type Output = T; fn get(self) -> T { self.1.run(self.0.get()) } }
struct Service<F>(Map<F, fn(String) -> Result<String, Infallible>>);
impl<F> Fut for Service<F> where Map<F, fn(String) -> Result<String, Infallible>>: Fut {
    type Output = <Map<F, fn(String) -> Result<String, Infallible>> as Fut>::Output;
    fn get(self) -> Self::Output { self.0.get() }
}
struct Fails<F>(F);
impl<F, T, E> Fut for Fails<F> where F: Fut<Output = Result<T, E>>, T: Into<String> {
    type Output = Result<String, E>;
    fn get(self) -> Self::Output { match self.0.get() { Ok(x) => Ok(x.into()), Err(e) => Err(e)? } }
}
struct Shown<F>(F);
impl<F, T, E> Fut for Shown<F> where F: Fut<Output = Result<T, E>>, T: std::fmt::Debug {
    type Output = Result<String, E>;
    fn get(self) -> Self::Output { let x = self.0.get()?; Ok(format!("{:?} {} {}", x, type_name::<T>(), type_name::<E>())) }
}
fn both<A, R>(f: fn(A) -> Option<R>, a: A) -> (Option<R>, &'static str) { (f(a), type_name::<R>()) }
fn result<G: Once<u8>>(_: &G) -> &'static str { type_name::<G::Output>() }
fn half(x: u8) -> Option<u16> { Some(x as u16 / 2) }
fn lent(x: &u8) -> Option<&u8> { Some(x) }
mod polled {
    use std::{convert::Infallible, future::Future, pin::Pin, task::{ready, Context, Poll, Waker}};
    trait Once1<A> { type Output; fn call1(self, a: A) -> Self::Output; }
    impl<T, A, R> Once1<A> for T where T: FnOnce(A) -> R { type Output = R; fn call1(self, a: A) -> R { self(a) } }
    struct Map<F, G> { future: Pin<Box<F>>, f: Option<G> }
    impl<F: Future, G: Unpin, T> Future for Map<F, G> where G: Once1<F::Output, Output = T> {
        type Output = T;
        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
            let x = ready!(self.future.as_mut().poll(cx));
            Poll::Ready(self.f.take().unwrap().call1(x))
        }
    }
    struct Service<F> { future: Map<F, fn(String) -> Result<String, Infallible>> }
    impl<F> Future for Service<F> where Map<F, fn(String) -> Result<String, Infallible>>: Future {
        type Output = <Map<F, fn(String) -> Result<String, Infallible>> as Future>::Output;
        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { Pin::new(&mut self.future).poll(cx) }
    }
    struct Answer<F> { inner: F }
    impl<F: Unpin, T, E> Future for Answer<F> where F: Future<Output = Result<T, E>>, T: Into<String> {
        type Output = Result<String, E>;
        fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
            let x = ready!(Pin::new(&mut self.inner).poll(cx)?);
            Poll::Ready(Ok(x.into()))
        }
    }
    pub fn main() {
        let made: Pin<Box<dyn Future<Output = String> + Send>> = Box::pin(async { "made".to_string() });
        let mut a = Answer { inner: Service { future: Map { future: Box::pin(made), f: Some(Ok as _) } } };
        println!("{:?}", Pin::new(&mut a).poll(&mut Context::from_waker(Waker::noop())));
    }
}
fn main() {
    polled::main();
    println!("{:?}", Fails(Service(Map(Ready("b".to_string()), Ok as _))).get());
    println!("{:?}", Shown(Service(Map(Ready("a".to_string()), Ok as _))).get());
    println!("{:?}", Shown(Map(Ready(3u8), (|x| if x > 2 { Err(x) } else { Ok(1i8) }) as fn(u8) -> Result<i8, u8>)).get());
    println!("{:?} {}", both(half, 9), result(&(half as fn(u8) -> Option<u16>)));
    println!("{:?} {}", lent(&4), type_name::<fn(&u8) -> Option<&u8>>());
}
