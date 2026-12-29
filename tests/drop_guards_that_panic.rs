// DropGuard::dismiss drops the value if the closure's destructor panics.
use std::mem::DropGuard; use std::panic::*;
fn main() {
    let mut dropped = false; let v = DropGuard::new((), |_| dropped = true); let bomb = DropGuard::new((), |_| panic!()); let f = move |_| { let _b = bomb; };
    let r = catch_unwind(AssertUnwindSafe(|| { let g = DropGuard::new(v, f); DropGuard::dismiss(g); })); println!("{} {}", r.is_err(), dropped);
}
