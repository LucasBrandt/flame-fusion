// A `&mut &mut &mut F` is a future as well, in whatever is made of it, called by its type or through a `dyn Future`.
use std::future::Future;
use std::pin::{pin, Pin};
use std::task::{Context, Poll, Waker};
struct Held<F>(F, u8);
impl<F: Future<Output = u8> + Unpin> Future for Held<F> {
    type Output = u8;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u8> {
        self.1 += 1;
        if self.1 < 3 { return Poll::Pending; }
        Pin::new(&mut self.0).poll(cx).map(|x| x + 1)
    }
}
fn run<F: Future>(f: F) -> F::Output {
    let mut f = pin!(f);
    let mut cx = Context::from_waker(Waker::noop());
    let mut n = 0;
    loop { n += 1; if let Poll::Ready(x) = f.as_mut().poll(&mut cx) { println!("{n} polls"); return x; } }
}
fn drive(mut f: Pin<Box<dyn Future<Output = u8> + '_>>) -> u8 {
    let mut cx = Context::from_waker(Waker::noop());
    loop { if let Poll::Ready(x) = f.as_mut().poll(&mut cx) { return x; } }
}
struct Named<F>(F, &'static str);
impl<F: Future<Output = u8> + Unpin> Future for Named<F> {
    type Output = u8;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u8> { println!("{}", self.1); Pin::new(&mut self.0).poll(cx) }
}
fn main() {
    let mut a = Box::pin(async { 9u8 });
    let mut b = &mut a;
    let mut c = &mut b;
    println!("{}", drive(Box::pin(Named(&mut c, "only ever an object"))));
    let mut a = Box::pin(async { 7u8 });
    let mut b = &mut a;
    let mut c = &mut b;
    let d = &mut c;
    println!("{}", run(Held(d, 0)));
    let mut a = Box::pin(async { 8u8 });
    let mut b = &mut a;
    let mut c = &mut b;
    let d = &mut c;
    println!("{}", run(async move { Held(d, 1).await }));
    let mut a = Box::pin(async { 9u8 });
    let mut b = &mut a;
    let mut c = &mut b;
    let d = &mut c;
    let f: Pin<Box<dyn Future<Output = u8> + '_>> = Box::pin(Held(d, 1));
    println!("{}", run(f));
    // The same around a future of our own, which is an enum, and with what the types are to be told by each.
    let mut a = Two::A(std::future::ready(1u8));
    let mut b = &mut a;
    let mut c = &mut b;
    println!("{}", run(Held(&mut c, 0)));
    let mut a = Two::B(Held(std::future::ready(1u8), 1));
    let mut b = &mut a;
    let mut c = &mut b;
    let mut d = &mut c;
    println!("{}", run(async move { (&mut d).await }));
    println!("{}", run(Sized2(&mut &mut &mut std::future::ready(1u8), [0u16; 3])));
    println!("{}", run(Sized2(std::future::ready(1u8), 0u8)));
    let all: Vec<Pin<Box<dyn Future<Output = usize>>>> = vec![Box::pin(Sized2(Box::pin(Box::pin(Box::pin(std::future::ready(1u8)))), 7u64)), Box::pin(Sized2(std::future::ready(1u8), 'c'))];
    for f in all { println!("{}", run(f)); }
}
enum Two { A(std::future::Ready<u8>), B(Held<std::future::Ready<u8>>) }
impl Future for Two {
    type Output = u8;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u8> {
        match self.get_mut() { Two::A(x) => { println!("A"); Pin::new(x).poll(cx) } Two::B(x) => { println!("B"); Pin::new(x).poll(cx) } }
    }
}
struct Sized2<F, T>(F, T);
impl<F: Future<Output = u8> + Unpin, T: Unpin> Future for Sized2<F, T> {
    type Output = usize;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<usize> {
        Pin::new(&mut self.0).poll(cx).map(|x| x as usize + std::mem::size_of::<T>())
    }
}
