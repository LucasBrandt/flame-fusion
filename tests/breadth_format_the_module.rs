extern crate alloc;
mod fmt {
    pub mod fmt_layer {
        use crate::fmt::{format, FormatFields}; use alloc::{fmt, format};
        pub struct Layer<S, N = format::DefaultFields, E = format::Format<format::Full>, W = fn() -> i32> { w: W, n: N, e: E, c: format::FmtSpanConfig, s: std::marker::PhantomData<fn(S)> }
        impl<S> Default for Layer<S> { fn default() -> Self { Layer { w: || 5, n: format::DefaultFields, e: format::Format::default(), c: format::FmtSpanConfig { k: 1 }, s: std::marker::PhantomData } } }
        impl<S, N, L, T, W> Layer<S, N, format::Format<L, T>, W> where N: for<'w> FormatFields<'w> + 'static {
            pub fn without_time(self) -> Layer<S, N, format::Format<L, ()>, W> { Layer { w: self.w, n: self.n, e: self.e.without_time(), c: self.c.without_time(), s: self.s } }
        }
        impl<S, N, E, W: Fn() -> i32> Layer<S, N, E, W> { pub fn go(&self) -> i32 { if self.c.trace_close() { 0 } else { (self.w)() } } }
    }
    pub mod format {
        pub trait FormatFields<'w> { fn ff(&self) {} }
        pub struct DefaultFields; impl<'w> FormatFields<'w> for DefaultFields {}
        #[derive(Default)] pub struct Full; #[derive(Default)] pub struct Time;
        #[derive(Default)] pub struct Format<F = Full, T = Time> { f: F, pub(crate) t: T }
        impl<F, T> Format<F, T> { pub fn without_time(self) -> Format<F, ()> { Format { f: self.f, t: () } } }
        pub struct FmtSpanConfig { pub(super) k: u8 }
        impl FmtSpanConfig { pub(super) fn without_time(self) -> Self { Self { k: self.k } } pub(super) fn trace_close(&self) -> bool { self.k == 0 } }
    }
    pub use format::FormatFields;
    pub fn layer<S>() -> fmt_layer::Layer<S> { fmt_layer::Layer::default() }
}
fn main() { println!("{}", fmt::layer::<u8>().without_time().go()); }
