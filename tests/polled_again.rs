use std::future::Future; use std::pin::{pin, Pin}; use std::task::*;
async fn named(x: i32) -> i32 {
    x + 1
}
async fn boom() { panic!("inside") }
fn twice(f: impl Future) {
    let mut f = pin!(f);
    let mut cx = Context::from_waker(Waker::noop());
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let _ = f.as_mut().poll(&mut cx); }));
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| { let _ = f.as_mut().poll(&mut cx); }));
}
fn main() {
    twice(async { 5 });
    twice(named(3));
    twice(boom());
    let c = async |x: i32| x;
    twice(c(3));
}
