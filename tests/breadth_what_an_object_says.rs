// `Box::pin(f) as _`: into what, the trait object says that the whole becomes a part of.
use std::future::Future; use std::pin::Pin; use std::task::*;
type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send>>;
trait Service<R> { type Response; type Future: Future<Output = Self::Response>; fn call(&mut self, r: R) -> Self::Future; }
struct F<T>(T); impl<T: FnMut(R) -> Fu, R, Fu: Future> Service<R> for F<T> { type Response = Fu::Output; type Future = Fu; fn call(&mut self, r: R) -> Fu { (self.0)(r) } }
struct MapFuture<S, F> { inner: S, f: F } impl<R, S: Service<R>, F: FnMut(S::Future) -> Fut, Fut: Future<Output = T>, T> Service<R> for MapFuture<S, F> { type Response = T; type Future = Fut; fn call(&mut self, r: R) -> Fut { (self.f)(self.inner.call(r)) } }
trait Ext<R>: Service<R> { fn map_future<F, Fut, T>(self, f: F) -> MapFuture<Self, F> where Self: Sized, F: FnMut(Self::Future) -> Fut, Fut: Future<Output = T> { MapFuture { inner: self, f } } } impl<T: ?Sized + Service<R>, R> Ext<R> for T {}
struct Boxed<T, U>(Box<dyn Service<T, Response = U, Future = BoxFuture<U>> + Send>);
impl<T, U> Boxed<T, U> { fn new<S>(inner: S) -> Self where S: Service<T, Response = U> + Send + 'static, S::Future: Send + 'static { let inner = inner.map_future(|f| Box::pin(f) as _); Boxed(Box::new(inner)) } }
fn main() {
    let mut b = Boxed::new(F(|x: i32| async move { x + 1 })); let mut c = Boxed::new(F(|x: &'static str| std::future::ready(x.len())));
    let mut f = b.0.call(4); println!("{:?}", f.as_mut().poll(&mut Context::from_waker(Waker::noop()))); println!("{:?}", c.0.call("abc").as_mut().poll(&mut Context::from_waker(Waker::noop())));
    let v: Vec<Box<dyn Fn(i32) -> i32>> = vec![Box::new(|x| x) as _, Box::new(|x| x * 2) as _]; println!("{}", v[1](4));
}
