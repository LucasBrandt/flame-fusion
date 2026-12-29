mod other { use std::pin::Pin; pub trait PinnedDrop { unsafe fn drop(self: Pin<&mut Self>); } }
use std::pin::Pin;
struct S<T: std::fmt::Debug>(T);
const _: () = {
    impl<T: std::fmt::Debug> Drop for S<T> { fn drop(&mut self) { let p = unsafe { Pin::new_unchecked(self) }; unsafe { other::PinnedDrop::drop(p) } } }
};
impl<T: std::fmt::Debug> other::PinnedDrop for S<T> { unsafe fn drop(self: Pin<&mut Self>) { fn inner<T: std::fmt::Debug>(s: Pin<&mut S<T>>) { println!("pinned {:?}", s.0); } inner(self); } }
fn main() { let s = S(1); drop(s); }
