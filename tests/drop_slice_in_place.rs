// Dropping a slice in place goes on after a panic.
use std::panic::{catch_unwind, AssertUnwindSafe}; use std::cell::Cell; use std::ptr;
struct B<'a>(&'a Cell<i32>, i32); impl<'a> Drop for B<'a> { fn drop(&mut self) { let n = self.0.get(); self.0.set(n + 1); println!("drop {}", self.1); if n == 0 { panic!("first") } } }
fn main() {
    let c = Cell::new(0);
    let mut v = std::mem::ManuallyDrop::new(vec![B(&c, 1), B(&c, 2), B(&c, 3)]);
    let r = catch_unwind(AssertUnwindSafe(|| unsafe { ptr::drop_in_place(&mut v[..]) })); println!("{} {}", r.is_err(), c.get());
    c.set(0); let mut a = std::mem::ManuallyDrop::new([B(&c, 1), B(&c, 2), B(&c, 3)]);
    let r = catch_unwind(AssertUnwindSafe(|| unsafe { ptr::drop_in_place(&mut *a) })); println!("{} {}", r.is_err(), c.get());
    c.set(0); let mut m: [std::mem::MaybeUninit<B>; 4] = [const { std::mem::MaybeUninit::uninit() }; 4]; for i in 0..3 { m[i].write(B(&c, i as i32)); }
    let r = catch_unwind(AssertUnwindSafe(|| unsafe { ptr::drop_in_place(ptr::slice_from_raw_parts_mut(m.as_mut_ptr() as *mut B, 3)) })); println!("{} {}", r.is_err(), c.get());
}
