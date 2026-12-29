//# futures-task = "0.3"
use futures_task::{noop_waker_ref, waker, ArcWake, FutureObj, LocalFutureObj};
use std::future::Future;
use std::pin::Pin;
use std::sync::{atomic::{AtomicUsize, Ordering}, Arc};
use std::task::Context;
struct Counter(AtomicUsize);
impl ArcWake for Counter {
    fn wake_by_ref(this: &Arc<Self>) {
        this.0.fetch_add(1, Ordering::SeqCst);
    }
}
fn main() {
    let c = Arc::new(Counter(AtomicUsize::new(0)));
    let w = waker(c.clone());
    w.wake_by_ref();
    w.clone().wake();
    println!("{} {}", c.0.load(Ordering::SeqCst), Arc::strong_count(&c));
    drop(w);
    println!("{}", Arc::strong_count(&c));
    let mut cx = Context::from_waker(noop_waker_ref());
    let mut f = FutureObj::new(Box::new(async { 5 }));
    println!("{:?}", Pin::new(&mut f).poll(&mut cx));
    let mut f: LocalFutureObj<'_, ()> = Box::pin(async { println!("local") }).into();
    println!("{:?}", Pin::new(&mut f).poll(&mut cx));
}
