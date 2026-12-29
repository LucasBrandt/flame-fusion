// As in waker_constants.rs, but inside a function and the other way around.
use std::task::*;
fn main() {
    const VOID_TABLE: RawWakerVTable = RawWakerVTable::new(|_| VOID_WAKER, |_| {}, |_| {}, |_| {});
    const VOID_WAKER: RawWaker = RawWaker::new(&(), &VOID_TABLE);
    static WAKER: Waker = unsafe { Waker::from_raw(VOID_WAKER) };
    WAKER.wake_by_ref();
    println!("ok");
}
