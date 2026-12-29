//# atomic-waker = "1"
use atomic_waker::AtomicWaker;
use std::sync::{atomic::{AtomicBool, Ordering::SeqCst}, Arc};
use std::task::{Context, Poll, Wake};
struct W(AtomicBool);
impl Wake for W { fn wake(self: Arc<Self>) { self.0.store(true, SeqCst) } }
fn main() {
    let a = Arc::new(AtomicWaker::new());
    let set = Arc::new(AtomicBool::new(false));
    let w = Arc::new(W(AtomicBool::new(false)));
    let waker = w.clone().into();
    let cx = Context::from_waker(&waker);
    let (a2, s2) = (a.clone(), set.clone());
    let mut poll = move || { a2.register(cx.waker()); if s2.load(SeqCst) { Poll::Ready(1) } else { Poll::Pending } };
    println!("{:?} {}", poll(), w.0.load(SeqCst));
    set.store(true, SeqCst);
    a.wake();
    println!("{:?} {} {:?}", poll(), w.0.load(SeqCst), a.take().is_some());
}
