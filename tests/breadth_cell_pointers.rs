use std::cell::UnsafeCell; use std::mem::ManuallyDrop; use std::sync::Arc;
struct Cell_<T>(UnsafeCell<T>);
impl<T> Cell_<T> { fn with<R>(&self, f: impl FnOnce(*const T) -> R) -> R { f(self.0.get()) } }
struct Gl { n: i32 }
struct Col { global: Arc<Gl> }
#[repr(C)] struct Loc { h: usize, c: Cell_<ManuallyDrop<Col>>, k: std::sync::atomic::AtomicUsize }
impl Loc { fn col(&self) -> &Col { self.c.with(|c| unsafe { &**c }) } fn g(&self) -> &Gl { &self.col().global } }
fn main() { let l = Box::into_raw(Box::new(Loc { h: 1, k: 0.into(), c: Cell_(UnsafeCell::new(ManuallyDrop::new(Col { global: Arc::new(Gl { n: 5 }) }))) })); let r = unsafe { &*l }; println!("{} {}", r.g().n, r.h);
 let c: Col = unsafe { std::ptr::read(r.c.with(|c| &*(*c))) }; println!("{}", c.global.n); let h = l as *const usize; println!("{}", unsafe { *h }); }
