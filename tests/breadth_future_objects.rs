use std::future::Future; use std::pin::Pin; use std::task::{Context, Waker, Poll};
struct Obj<T> { f: *mut (dyn Future<Output = T> + 'static), d: unsafe fn(*mut (dyn Future<Output = T> + 'static)) }
unsafe trait Un<T>: 'static { fn into_raw(self) -> *mut (dyn Future<Output = T> + 'static); unsafe fn drop(p: *mut (dyn Future<Output = T> + 'static)); }
unsafe impl<T, F: Future<Output = T> + 'static> Un<T> for Box<F> where T: 'static { fn into_raw(self) -> *mut (dyn Future<Output = T>) { Box::into_raw(self) } unsafe fn drop(p: *mut (dyn Future<Output = T>)) { drop(Box::from_raw(p.cast::<F>())) } }
impl<T> Obj<T> { fn new<F: Un<T>>(f: F) -> Self { Obj { f: f.into_raw(), d: F::drop } } }
impl<T> Drop for Obj<T> { fn drop(&mut self) { unsafe { (self.d)(self.f) } } }
impl<T> Future for Obj<T> { type Output = T; fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> { unsafe { Pin::new_unchecked(&mut *self.f).poll(cx) } } }
struct D(i32); impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
unsafe impl<T: 'static> Un<T> for Box<dyn Future<Output = T>> { fn into_raw(self) -> *mut (dyn Future<Output = T>) { Box::into_raw(self) } unsafe fn drop(p: *mut (dyn Future<Output = T>)) { drop(Box::from_raw(p)) } }
fn main() { let b: Box<dyn Future<Output = u8>> = Box::new(async { 9 }); { let mut o = Obj::new(b); println!("{:?}", Pin::new(&mut o).poll(&mut Context::from_waker(Waker::noop()))); } let mut cx = Context::from_waker(Waker::noop()); let mut f = Obj::new(Box::new(async { 5 })); println!("{:?}", Pin::new(&mut f).poll(&mut cx)); let g = Obj::new(Box::new(async { let d = D(1); std::future::pending::<()>().await; d.0 })); { let mut g = g; println!("{:?}", Pin::new(&mut g).poll(&mut cx)); } let d = D(2); drop(Obj::new(Box::new(async move { d.0 }))); println!("end"); }
