use std::future::Future;
use std::pin::{pin, Pin};
use std::task::{Context, Poll, Waker};
struct Loud(&'static str);
impl Drop for Loud { fn drop(&mut self) { println!("drop {}", self.0); } }
enum Steps { One(Loud), Two(u8), Done }
impl Future for Steps {
    type Output = u8;
    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<u8> {
        println!("poll");
        match &*self {
            Steps::One(_) => { self.set(Steps::Two(4)); Poll::Pending }
            Steps::Two(n) => { let n = *n; *self = Steps::Done; Poll::Ready(n) }
            Steps::Done => panic!("again"),
        }
    }
}
enum Never { Ever(Loud, u8) }
impl Future for Never { type Output = (); fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> { let Never::Ever(_, n) = self.get_mut(); *n += 1; if *n > 3 { Poll::Ready(()) } else { Poll::Pending } } }
async fn all() -> u8 {
    let a = Steps::One(Loud("a")).await;
    let mut s = Steps::Two(6);
    let b = (&mut s).await;
    println!("{}", matches!(s, Steps::Done));
    let mut p = pin!(Steps::Two(7));
    let c = p.as_mut().await;
    println!("{}", matches!(*p, Steps::Done));
    Never::Ever(Loud("n"), 1).await;
    println!("after n");
    let keep = Never::Ever(Loud("k"), 1);
    keep.await;
    println!("after k");
    Never::Ever(Loud("cut"), 0).await;
    a + b + c
}
fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    let mut f = pin!(all());
    let r = loop { println!("--"); if let Poll::Ready(r) = f.as_mut().poll(&mut cx) { break r; } };
    println!("{r}");
    let mut g = Box::pin(all());
    for _ in 0..7 { println!("{}", g.as_mut().poll(&mut cx).is_pending()); }
    drop(g);
    println!("end");
}
