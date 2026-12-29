//# crossbeam-epoch = "0.9"
use crossbeam_epoch::{self as epoch, Atomic, Owned};
use std::sync::atomic::Ordering::{AcqRel, Acquire, Relaxed};
fn main() {
    let a = Atomic::new(1234);
    let guard = &epoch::pin();
    let p = a.load(Acquire, guard);
    println!("{:?} {}", unsafe { p.as_ref() }, p.is_null());
    let old = a.swap(Owned::new(5), AcqRel, guard);
    unsafe { guard.defer_destroy(old) };
    let cur = a.load(Relaxed, guard);
    println!("{}", a.compare_exchange(cur, Owned::new(cur_value(cur) + 1), AcqRel, Acquire, guard).is_ok());
    println!("{:?} {}", unsafe { a.load(Acquire, guard).deref() }, a.load(Acquire, guard).with_tag(1).tag());
    unsafe { drop(a.into_owned()) };
}
fn cur_value(p: epoch::Shared<i32>) -> i32 { unsafe { *p.deref() } }
