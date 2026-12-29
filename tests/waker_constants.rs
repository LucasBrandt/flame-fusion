// A table of functions and the waker made from it, each a constant that mentions the other.
use std::future::Future;
use std::pin::pin;
use std::ptr;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

static WOKEN: AtomicU32 = AtomicU32::new(0);

const RAW: RawWaker = RawWaker::new(ptr::null(), &TABLE);
const TABLE: RawWakerVTable = RawWakerVTable::new(|_| RAW, |_| { WOKEN.fetch_add(1, Relaxed); }, |_| { WOKEN.fetch_add(10, Relaxed); }, |_| {});
const WAKER: &Waker = &unsafe { Waker::from_raw(RAW) };

mod other {
    use super::*;
    const VTAB: RawWakerVTable = RawWakerVTable::new(|_| raw(), nop, nop, nop);
    fn nop(_: *const ()) {}
    const fn raw() -> RawWaker {
        RawWaker::new(ptr::null(), &VTAB)
    }
    pub static QUIET: Waker = unsafe { Waker::from_raw(raw()) };
}

struct Twice(u32);

impl Future for Twice {
    type Output = u32;
    fn poll(mut self: std::pin::Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        self.0 += 1;
        cx.waker().wake_by_ref();
        cx.waker().clone().wake();
        if self.0 < 2 { Poll::Pending } else { Poll::Ready(self.0) }
    }
}

fn main() {
    for waker in [WAKER, &other::QUIET] {
        let mut cx = Context::from_waker(waker);
        let mut f = pin!(Twice(0));
        println!("{:?} {:?} {}", f.as_mut().poll(&mut cx), f.as_mut().poll(&mut cx), WOKEN.load(Relaxed));
    }
}
