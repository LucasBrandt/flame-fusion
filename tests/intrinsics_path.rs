#![allow(deprecated, deprecated_in_future, unused, unstable_features)] #![allow(unstable_imports)]
use std::intrinsics::copy_nonoverlapping;
use core::intrinsics::{transmute, write_bytes, copy};
fn main() {
    let a = [1u8, 2, 3]; let mut b = [0u8; 3];
    unsafe { copy_nonoverlapping(a.as_ptr(), b.as_mut_ptr(), 2); println!("{b:?}"); write_bytes(b.as_mut_ptr().add(1), 9, 2); println!("{b:?}"); copy(b.as_ptr(), b.as_mut_ptr().add(1), 2); println!("{b:?}"); }
    println!("{}", unsafe { transmute::<u32, f32>(0x40490fdb) });
    unsafe { std::intrinsics::write_bytes(b.as_mut_ptr(), 7, 1) }; println!("{b:?}");
}
