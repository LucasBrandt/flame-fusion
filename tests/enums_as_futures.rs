use std::future::Future;
use std::pin::{pin, Pin};
use std::task::{Context, Poll, Waker};
struct Loud(&'static str);
impl Drop for Loud { fn drop(&mut self) { println!("drop {}", self.0); } }
enum Steps { One(Loud, u8), Two(u8), Done }
impl Future for Steps {
    type Output = u8;
    fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<u8> {
        println!("poll");
        match &*self {
            Steps::One(_, n) => { let n = *n; self.set(Steps::Two(n)); Poll::Pending }
            Steps::Two(n) => { let n = *n; *self = Steps::Done; Poll::Ready(n) }
            Steps::Done => panic!("again"),
        }
    }
}
enum Either<A, B> { A(A), B(B) }
impl<A: Future<Output = u8> + Unpin, B: Future<Output = u8> + Unpin> Future for Either<A, B> {
    type Output = u8;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u8> {
        match self.get_mut() { Either::A(x) => { println!("A"); Pin::new(x).poll(cx) } Either::B(x) => { println!("B"); Pin::new(x).poll(cx) } }
    }
}
type Boxed = Pin<Box<dyn Future<Output = u8>>>;
fn drive(mut f: Boxed) -> u8 {
    let mut cx = Context::from_waker(Waker::noop());
    loop { if let Poll::Ready(x) = f.as_mut().poll(&mut cx) { return x; } }
}
fn once(f: Pin<&mut dyn Future<Output = u8>>) -> bool { f.poll(&mut Context::from_waker(Waker::noop())).is_ready() }
fn hidden(n: u8) -> impl Future<Output = u8> { Steps::One(Loud("hidden"), n) }
fn either(b: bool) -> Boxed { if b { Box::pin(Steps::Two(1)) } else { Box::pin(async { Steps::One(Loud("in async"), 2).await + 1 }) } }
fn main() {
    println!("{}", drive(Box::pin(Either::<std::future::Ready<u8>, _>::B(std::future::ready(4)))));
    println!("{}", drive(Box::pin(Either::<Boxed, Steps>::B(Steps::One(Loud("b"), 5)))));
    println!("{}", drive(Box::pin(Either::<Boxed, Steps>::A(Box::pin(Steps::One(Loud("a"), 6))))));
    println!("{} {}", drive(either(true)), drive(either(false)));
    println!("{}", drive(Box::pin(hidden(9))));
    let mut s = Steps::One(Loud("lent"), 7);
    { let p: Pin<&mut dyn Future<Output = u8>> = Pin::<&mut Steps>::new(&mut s); println!("{}", once(p)); }
    println!("{}", matches!(s, Steps::Two(7)));
    println!("{}", once(Pin::<&mut Steps>::new(&mut s)));
    println!("{}", matches!(s, Steps::Done));
    let mut p = pin!(Steps::One(Loud("pinned"), 7));
    println!("{} {}", once(p.as_mut()), matches!(*p, Steps::Two(_)));
    let b: Box<Steps> = Box::new(Steps::One(Loud("boxed"), 8));
    println!("{}", drive(Box::into_pin(b)));
    let b = Box::pin(Steps::One(Loud("later"), 8));
    let mut d: Boxed = b;
    println!("{}", once(d.as_mut()));
    drop(d);
    let unpolled: Boxed = Box::pin(Steps::One(Loud("unpolled"), 8));
    println!("--");
    drop(unpolled);
    let mut all: Vec<Boxed> = vec![Box::pin(Steps::Two(1)), Box::pin(async { 2 }), either(true), Box::pin(Steps::One(Loud("v"), 3))];
    all.retain_mut(|f| !once(f.as_mut()));
    println!("{}", all.len());
    let mut o: Option<Boxed> = Some(Box::pin(Steps::Two(3)));
    println!("{}", once(o.as_mut().unwrap().as_mut()));
    println!("{}", drive(Box::pin(async { let f: Boxed = Box::pin(Steps::One(Loud("awaited"), 3)); let r = f.await; println!("awaited"); r })));
    let mut u: Box<dyn Future<Output = u8> + Unpin> = Box::new(Steps::One(Loud("unpin"), 3));
    println!("{}", once(Pin::<&mut Box<dyn Future<Output = u8> + Unpin>>::new(&mut u)));
    println!("end");
}
