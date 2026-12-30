// What dev/fuzz futures found: arguments of a future nobody polled, and what a panic in one ends.
#![allow(warnings)]
use std::{cell::{Cell, RefCell}, collections::VecDeque, fmt::Debug, future::{self, Future, IntoFuture}, panic::{self, AssertUnwindSafe}, pin::{pin, Pin}, rc::Rc, sync::{atomic::{AtomicUsize, Ordering::SeqCst}, Arc}, task::{Context, Poll, Wake, Waker}};
thread_local!(static N: Cell<i32> = Cell::new(0));
fn t(s: &str) { print!("{s};"); N.with(|n| { n.set(n.get() - 1); if n.get() == 0 { print!("!!"); panic!("tick") } }) }
fn show<T: Debug>(x: T) { print!("{x:?} "); t("") }
#[derive(Debug, PartialEq)] struct D(i32); impl Drop for D { fn drop(&mut self) { print!("~{} ", self.0); } } impl D { fn val(&self) -> i32 { self.0 } }
#[derive(Debug)] struct S { a: D, b: D, n: i32 }
fn d(n: i32) -> D { print!("+{n} "); D(n) } fn ds(n: i32) -> S { S { a: D(n), b: D(n + 1), n } }
struct W(AtomicUsize); impl Wake for W { fn wake(self: Arc<Self>) { self.0.fetch_add(1, SeqCst); } fn wake_by_ref(self: &Arc<Self>) { self.0.fetch_add(100, SeqCst); } }
fn block_on<F: Future>(f: F) -> F::Output { let w = Arc::new(W(AtomicUsize::new(0))); let k = Waker::from(w.clone()); let mut cx = Context::from_waker(&k); let mut f = pin!(f); for i in 0..40 { if let Poll::Ready(x) = f.as_mut().poll(&mut cx) { print!("[{} {}] ", i, w.0.load(SeqCst)); return x; } print!(". "); } panic!("stuck") }
fn some_polls<F: Future>(f: F, n: usize) -> Option<F::Output> { let mut cx = Context::from_waker(Waker::noop()); let mut f = Box::pin(f); for _ in 0..n { if let Poll::Ready(x) = f.as_mut().poll(&mut cx) { return Some(x); } print!(". "); } print!("give up "); None }
struct Yi { left: u32, id: i32 } impl Future for Yi { type Output = i32; fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<i32> { print!("y{} ", self.id); if self.left == 0 { return Poll::Ready(self.id); } self.left -= 1; if self.left % 2 == 0 { cx.waker().wake_by_ref() } else { cx.waker().clone().wake() } Poll::Pending } } impl Drop for Yi { fn drop(&mut self) { print!("~y{}:{} ", self.id, self.left); } }
fn yi(left: u32, id: i32) -> Yi { Yi { left, id } }
type Bf<'a, T> = Pin<Box<dyn Future<Output = T> + 'a>>;
struct Join<'a, A, B>(Bf<'a, A>, Bf<'a, B>, Option<A>, Option<B>); impl<A: Unpin, B: Unpin> Future for Join<'_, A, B> { type Output = (A, B); fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<(A, B)> { let me = &mut *self; if me.2.is_none() { if let Poll::Ready(x) = me.0.as_mut().poll(cx) { me.2 = Some(x); } } if me.3.is_none() { if let Poll::Ready(x) = me.1.as_mut().poll(cx) { me.3 = Some(x); } } if me.2.is_some() && me.3.is_some() { Poll::Ready((me.2.take().unwrap(), me.3.take().unwrap())) } else { Poll::Pending } } }
#[derive(Debug)] enum Ei<A, B> { L(A), R(B) }
struct Sel<A, B>(Option<A>, Option<B>); impl<A: Future + Unpin, B: Future + Unpin> Future for Sel<A, B> { type Output = Ei<(A::Output, B), (B::Output, A)>; fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { if let Poll::Ready(x) = Pin::new(self.0.as_mut().unwrap()).poll(cx) { return Poll::Ready(Ei::L((x, self.1.take().unwrap()))); } if let Poll::Ready(x) = Pin::new(self.1.as_mut().unwrap()).poll(cx) { return Poll::Ready(Ei::R((x, self.0.take().unwrap()))); } Poll::Pending } }
async fn race<A: Debug, B: Debug>(a: impl Future<Output = A>, b: impl Future<Output = B>) -> i32 { let (a, b) = (Box::pin(a), Box::pin(b)); match Sel(Some(a), Some(b)).await { Ei::L((x, rest)) => { show(x); drop(rest); 1 } Ei::R((x, _rest)) => { show(x); 2 } } }
fn join<'a, A, B>(a: impl Future<Output = A> + 'a, b: impl Future<Output = B> + 'a) -> Join<'a, A, B> { Join(Box::pin(a), Box::pin(b), None, None) }
struct All<'a, T>(Vec<(Option<Bf<'a, T>>, Option<T>)>); impl<T: Unpin> Future for All<'_, T> { type Output = Vec<T>; fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Vec<T>> { let mut left = 0; for (f, x) in self.0.iter_mut() { if let Some(g) = f { match g.as_mut().poll(cx) { Poll::Ready(y) => { *x = Some(y); *f = None; } Poll::Pending => left += 1 } } } if left > 0 { return Poll::Pending; } Poll::Ready(self.0.iter_mut().map(|x| x.1.take().unwrap()).collect()) } }
struct Ex<'a> { q: VecDeque<(i32, Bf<'a, ()>)> } impl<'a> Ex<'a> { fn new() -> Self { Ex { q: VecDeque::new() } } fn spawn(&mut self, id: i32, f: impl Future<Output = ()> + 'a) { self.q.push_back((id, Box::pin(f))); } fn run(&mut self, most: usize) { let mut cx = Context::from_waker(Waker::noop()); for _ in 0..most { let Some((id, mut f)) = self.q.pop_front() else { print!("idle "); return }; print!("<{id} "); match f.as_mut().poll(&mut cx) { Poll::Ready(()) => print!("done{id}> "), Poll::Pending => { print!("wait{id}> "); self.q.push_back((id, f)); } } } } }
struct Ch(RefCell<VecDeque<D>>); impl Ch { fn put(&self, x: D) { self.0.borrow_mut().push_back(x); } fn get(&self) -> impl Future<Output = D> + '_ { future::poll_fn(move |_| match self.0.borrow_mut().pop_front() { Some(x) => Poll::Ready(x), None => Poll::Pending }) } }
trait Svc { const ID: i32; async fn call(&self, x: D) -> i32; fn twice(&self, n: i32) -> impl Future<Output = i32> { async move { let a = self.call(D(n)).await; a + self.call(D(n + 1)).await } } }
struct Sa(D); impl Svc for Sa { const ID: i32 = 1; async fn call(&self, x: D) -> i32 { let _g = d(Self::ID + 700); yi(1, x.0).await + self.0.0 } } struct Sb; impl Svc for Sb { const ID: i32 = 2; async fn call(&self, x: D) -> i32 { drop(x); yi(0, 71).await } fn twice(&self, n: i32) -> impl Future<Output = i32> { t("tw"); future::ready(n) } }
struct Into3(D); impl IntoFuture for Into3 { type Output = i32; type IntoFuture = Yi; fn into_future(self) -> Yi { yi(1, self.0.0) } }
async fn two(a: D, b: D) -> i32 { t("two"); yi(1, a.0).await; b.0 }
async fn odd(_: D, (x, _): (D, D), S { a, .. }: S, ref r: D) -> i32 { t("odd"); yi(1, 80).await; x.0 + a.0 + r.0 }
async fn lend(a: &D, n: u32) -> i32 { let _g = d(a.0 + 500); yi(n, a.0).await }
async fn res(ok: bool, n: i32) -> Result<D, i32> { yi(1, n).await; if ok { Ok(d(n)) } else { Err(n) } }
fn boxed(n: i32) -> Bf<'static, i32> { Box::pin(async move { let _x = d(n); if n > 902 { return n; } let y = boxed(n + 1).await; y + 1 }) }
fn plain(x: D) -> impl Future<Output = i32> { t("plain"); async move { let r = &x; yi(1, r.0).await; r.0 } }
fn f0() { show(block_on(async move { if lend(&d(6120), 1).await > 6115 { let _ = odd(D(6160), (D(6140), D(6141)), ds(6142), D(6180)); } else { }})); }
fn f1() { show(block_on(async move {  async { join(lend(&d(2240), 2), (async |x: D| { let v11 = race(yi(0, 2280), yi(0, 2290)).await; yi(1, x.0).await })(D(2310))).await.1 }.await + yi(2, 2320).await })); }
fn all(name: &str, f: fn()) { for n in 0..30 { print!("{name} {n}: "); N.with(|x| x.set(n)); let r = panic::catch_unwind(f); let done = n > 0 && N.with(|x| x.replace(0)) > 0; println!("{}", if r.is_ok() { "ok" } else { "caught" }); if done { break; } } }
fn main() {
  all("f0", f0);
  all("f1", f1);
}
