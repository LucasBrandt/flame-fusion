// Guards of one kind with a method, and of several without.
use std::cell::{Ref, RefCell, RefMut}; use std::sync::{Mutex, MutexGuard};
unsafe trait Stable {} unsafe impl<T> Stable for Ref<'_, T> {} unsafe impl<T> Stable for RefMut<'_, T> {}
trait Kind { fn kind(&self) -> i32; } impl Kind for MutexGuard<'_, i32> { fn kind(&self) -> i32 { **self } }
fn stable<T: Stable>(t: T) -> T { t }
fn main() { let c = RefCell::new(1); println!("{}", stable(c.borrow())); println!("{}", Mutex::new(3).lock().unwrap().kind()); }
