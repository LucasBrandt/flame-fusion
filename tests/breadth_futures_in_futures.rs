use std::future::Future; use std::pin::Pin; use std::task::*; type BoxError = Box<dyn std::error::Error + Send + Sync>;
struct RF<F> { i: F } impl<F: Unpin> Unpin for RF<F> {} impl<F: Future<Output = Result<T, E>>, T, E> Future for RF<F> { type Output = Result<T, E>; fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { let s = unsafe { self.get_unchecked_mut() }; Poll::Ready(ready!(unsafe { Pin::new_unchecked(&mut s.i) }.poll(cx))) } }
enum St<F> { C(F), O } struct LF<F> { st: St<F> } impl<F, T, E> Future for LF<F> where F: Future<Output = Result<T, E>>, E: Into<BoxError> { type Output = Result<T, BoxError>; fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { let s = unsafe { self.get_unchecked_mut() }; match &mut s.st { St::C(f) => Poll::Ready(ready!(unsafe { Pin::new_unchecked(f) }.poll(cx)).map_err(Into::into)), St::O => Poll::Ready(Err("over".into())) } } }
fn mk<F>(f: F) -> LF<RF<F>> { LF { st: St::C(RF { i: f }) } }
struct On<S: Future> { s: S } impl<S: Future> Future for On<S> { type Output = S::Output; fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { let s = unsafe { self.get_unchecked_mut() }; unsafe { Pin::new_unchecked(&mut s.s) }.poll(cx) } }
fn main() { let mut f = Box::pin(async {
  let go = |x: i32| async move { if x > 0 { Ok(x) } else { Err(BoxError::from("neg")) } };
  println!("{:?}", RF { i: go(1) }.await); println!("{:?}", mk(go(2)).await); println!("{}", mk(go(-2)).await.unwrap_err()); println!("{:?}", On { s: mk(go(4)) }.await); println!("{}", LF { st: St::O::<RF<std::future::Ready<Result<i32, String>>>> }.await.unwrap_err());
}); let _ = f.as_mut().poll(&mut Context::from_waker(Waker::noop())); }
