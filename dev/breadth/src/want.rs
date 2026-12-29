//# want = "0.3"
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Waker};
fn main() {
    let (mut gv, mut tk) = want::new();
    let mut cx = Context::from_waker(Waker::noop());
    println!("{:?} {}", gv.poll_want(&mut cx), gv.is_wanting());
    tk.want();
    println!("{:?}", pin!(gv.want()).poll(&mut cx));
    println!("{}", gv.give());
    tk.cancel();
    println!("{:?} {}", gv.poll_want(&mut cx), gv.is_canceled());
}
