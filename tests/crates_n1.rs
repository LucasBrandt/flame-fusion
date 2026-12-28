use std::cell::Cell; use std::mem::MaybeUninit; use std::sync::Once; use std::ops::Deref;
#[allow(deprecated)] pub use std::sync::ONCE_INIT;
pub struct Lazy<T: Sync>(Cell<MaybeUninit<T>>, Once);
impl<T: Sync> Lazy<T> { #[allow(deprecated)] pub const INIT: Self = Lazy(Cell::new(MaybeUninit::uninit()), ONCE_INIT);
 pub fn get<F>(&'static self, f: F) -> &T where F: FnOnce() -> T { self.1.call_once(|| { self.0.set(MaybeUninit::new(f())); }); unsafe { &*(*self.0.as_ptr()).as_ptr() } } }
unsafe impl<T: Sync> Sync for Lazy<T> {}
macro_rules! lz { ($N:ident : $T:ty = $e:expr) => { #[allow(non_camel_case_types)] struct $N { __private_field: () } static $N: $N = $N { __private_field: () }; impl Deref for $N { type Target = $T; fn deref(&self) -> &$T { fn __static_ref_initialize() -> $T { $e } fn __stability() -> &'static $T { static LAZY: Lazy<$T> = Lazy::INIT; LAZY.get(__static_ref_initialize) } __stability() } } }; }
lz!(NUMBER: u32 = times_two(3)); lz!(STRING: String = "hello".to_string()); lz!(UNIT: () = { println!("init"); () }); lz!(BX: [Box<u32>; 2] = [Box::new(1), Box::new(2)]);
fn times_two(n: u32) -> u32 { n * 2 }
fn main() { println!("{} {} {}", *NUMBER, *NUMBER, &**STRING); let s: &str = &STRING; println!("{}", s.len()); let _ = &*UNIT; let _ = &*UNIT; println!("{:?}", *BX); }
