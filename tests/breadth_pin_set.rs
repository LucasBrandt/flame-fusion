use std::future::Future; use std::pin::Pin; use std::task::{Context, Poll, Waker, ready};
enum MD<F: Future> { Fut { f: F }, Done { o: F::Output }, Gone }
enum Proj<'a, F: Future> { Fut { f: Pin<&'a mut F> }, Done { o: &'a mut F::Output }, Gone }
impl<F: Future> MD<F> {
    fn project(self: Pin<&mut Self>) -> Proj<'_, F> { unsafe { match self.get_unchecked_mut() { MD::Fut { f } => Proj::Fut { f: Pin::new_unchecked(f) }, MD::Done { o } => Proj::Done { o }, MD::Gone => Proj::Gone } } }
    fn output(self: Pin<&mut Self>) -> Option<&mut F::Output> { match self.project() { Proj::Done { o } => Some(o), _ => None } }
}
impl<F: Future> Future for MD<F> { type Output = ();
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let o = match self.as_mut().project() { Proj::Fut { f } => ready!(f.poll(cx)), Proj::Done { .. } => return Poll::Ready(()), Proj::Gone => panic!("gone") };
        self.set(MD::Done { o }); Poll::Ready(()) } }
fn main() { let mut cx = Context::from_waker(Waker::noop());
  let mut futs = (MD::Fut { f: async { 5 } }, MD::Fut { f: async { "x" } }); let futs = &mut futs;
  let (a, ..) = &mut *futs; let mut a = unsafe { Pin::new_unchecked(a) }; println!("{:?}", a.as_mut().poll(&mut cx)); println!("{:?}", a.output());
  let (_, b, ..) = &mut *futs; let mut b = unsafe { Pin::new_unchecked(b) }; println!("{:?} {:?}", Future::poll(b.as_mut(), &mut cx), b.output()); }
