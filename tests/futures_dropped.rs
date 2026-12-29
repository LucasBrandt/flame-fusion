use std::future::Future; use std::pin::{Pin, pin}; use std::task::{Context, Poll, Waker};
struct L(&'static str); impl Drop for L { fn drop(&mut self) { println!("drop {}", self.0); } }
struct Y(bool); impl Future for Y { type Output = (); fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<()> { if self.0 { Poll::Ready(()) } else { self.0 = true; Poll::Pending } } }
fn y() -> Y { Y(false) }
fn steps<F: Future>(f: F, n: usize) { let mut f = Box::pin(f); let mut cx = Context::from_waker(Waker::noop()); for i in 0..n { match f.as_mut().poll(&mut cx) { Poll::Ready(_) => { println!("ready at {i}"); break } Poll::Pending => println!("pending {i}") } } println!("dropping future"); drop(f); println!("dropped"); }
async fn a(x: L, _: L, _y: L) { let l = L("local"); y().await; println!("mid {}", x.0); { let _in = L("inner"); y().await; } y().await; println!("end {}", l.0); }
async fn b(x: L) { let v = vec![L("v0"), L("v1")]; for l in v { println!("at {}", l.0); y().await; } drop(x); y().await; }
async fn c(c: bool) { let x; if c { x = L("maybe"); y().await; println!("{}", x.0); } else { y().await } y().await }
async fn d() { let r = (L("t0"), { y().await; L("t1") }, { y().await; L("t2") }); println!("{}", r.2.0); }
async fn e() { y().await; panic!("boom") }
fn main() {
 for n in 0..5 { println!("== a {n}"); steps(a(L("x"), L("_"), L("_y")), n); } for n in 0..5 { println!("== b {n}"); steps(b(L("bx")), n); } for n in 0..4 { println!("== c {n}"); steps(c(n % 2 == 1), n); } for n in 0..4 { println!("== d {n}"); steps(d(), n); }
 let o = L("outer"); let blk = async { let _k = &o; y().await; println!("blk {}", o.0) }; steps(blk, 1); let blk = async move { let _m = L("m"); y().await; println!("blk {}", o.0) }; steps(blk, 1); let r = std::panic::catch_unwind(|| steps(async { let _z = L("z"); e().await }, 3)); println!("{}", r.is_err());
 let un = a(L("p"), L("q"), L("r")); drop(un); let mut p = pin!(d()); let _ = p.as_mut().poll(&mut Context::from_waker(Waker::noop())); println!("end main");
}
