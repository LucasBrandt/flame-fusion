use std::future::{Future, ready}; use std::pin::Pin; use std::task::*;
struct A1<F, N>(F, Option<N>); impl<F, N> Unpin for A1<F, N> {}
impl<F, N, T, E, U> Future for A1<F, N> where F: Future<Output = Result<T, E>>, N: FnOnce(T) -> U { type Output = Result<U, E>; fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { let r = unsafe { ready!(Pin::new_unchecked(&mut self.0).poll(cx)) }; let n = self.1.take().unwrap(); Poll::Ready(r.map(n)) } }
struct B1<F, N> { inner: A1<F, N> } impl<F, N> Unpin for B1<F, N> {} impl<F, N> Future for B1<F, N> where A1<F, N>: Future { type Output = <A1<F, N> as Future>::Output; fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { Pin::new(&mut self.inner).poll(cx) } }
fn main() { let mut f = Box::pin(async {
  let a = A1(ready(Ok::<usize, ()>(3)), Some(|n: usize| n.to_string())); println!("{:?}", a.await);
  let b = B1 { inner: A1(ready(Ok::<usize, ()>(3)), Some(|n: usize| n.to_string())) }; println!("{:?}", b.await);
}); let _ = f.as_mut().poll(&mut Context::from_waker(Waker::noop())); }
