// Futures that are dropped before their end give back the guards that they hold.
use std::cell::{RefCell, RefMut}; use std::future::Future; use std::pin::{Pin, pin}; use std::sync::{Mutex, MutexGuard}; use std::task::{Context, Poll, Waker};
struct Once(bool);
impl Future for Once { type Output = (); fn poll(mut self: Pin<&mut Self>, _: &mut Context) -> Poll<()> { if self.0 { Poll::Ready(()) } else { self.0 = true; Poll::Pending } } }
async fn hold(g: MutexGuard<'_, i32>) -> i32 { Once(false).await; *g }
async fn take(c: &RefCell<i32>) -> i32 { let mut g: RefMut<i32> = c.borrow_mut(); *g += 1; Once(false).await; *g }
fn main() {
    let m = Mutex::new(1); let c = RefCell::new(2); let mut cx = Context::from_waker(Waker::noop());
    { let f = hold(m.lock().unwrap()); println!("{}", m.try_lock().is_err()); drop(f); println!("{}", m.try_lock().is_ok()); }
    { let mut f = Box::pin(take(&c)); println!("{:?}", f.as_mut().poll(&mut cx)); println!("{}", c.try_borrow().is_err()); drop(f); println!("{}", c.try_borrow().is_ok()); }
    { let mut f = pin!(take(&c)); println!("{:?}", f.as_mut().poll(&mut cx)); println!("{:?}", f.as_mut().poll(&mut cx)); println!("{}", c.try_borrow().is_ok()); }
    let g = c.borrow_mut(); let b = async move { let k = *g; Once(false).await; k }; println!("{}", c.try_borrow().is_err()); drop(b); println!("{}", c.try_borrow().is_ok());
}
