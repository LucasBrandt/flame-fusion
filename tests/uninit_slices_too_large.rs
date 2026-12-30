// Slices of more bytes than there can be: which line of std complains depends on who asked, and on whether it is the slice
// itself that is too large or only together with the counts of an Rc.
use std::mem::MaybeUninit;
use std::panic::{catch_unwind, UnwindSafe};
use std::rc::Rc;
use std::sync::Arc;

fn t(f: impl FnOnce() + UnwindSafe) {
    println!("{}", catch_unwind(f).is_err());
}
#[repr(align(64))]
struct Wide(#[allow(dead_code)] u8);

fn main() {
    const MOST: usize = isize::MAX as usize;
    t(|| drop(Rc::<[u64]>::new_uninit_slice(usize::MAX)));
    t(|| drop(Arc::<[u64]>::new_uninit_slice(usize::MAX)));
    t(|| drop(Rc::<[u8]>::new_uninit_slice(MOST)));
    t(|| drop(Arc::<[u8]>::new_uninit_slice(MOST)));
    t(|| drop(Rc::<[u8]>::new_uninit_slice(MOST - 16)));
    t(|| drop(Rc::<[u64]>::new_uninit_slice(MOST / 8)));
    t(|| drop(Arc::<[u64]>::new_uninit_slice(MOST / 8)));
    t(|| drop(Rc::<[Wide]>::new_uninit_slice(MOST / 64)));
    t(|| drop(Rc::<[Wide]>::new_uninit_slice(MOST / 64 + 1)));
    t(|| drop(Box::<[u64]>::new_uninit_slice(usize::MAX)));
    t(|| drop(Box::<[u8]>::new_uninit_slice(MOST + 1)));
    t(|| drop(Rc::<[u64]>::new_zeroed_slice(usize::MAX)));
    t(|| drop(Arc::<[u64]>::new_zeroed_slice(usize::MAX)));
    t(|| drop(Rc::<[u8]>::new_zeroed_slice(MOST)));
    t(|| drop(Arc::<[u8]>::new_zeroed_slice(MOST)));
    t(|| drop(Box::<[u64]>::new_zeroed_slice(usize::MAX)));
    let none: Rc<[MaybeUninit<()>]> = Rc::new_uninit_slice(3);
    println!("{}", none.len());
    let some = Arc::<[u16]>::new_zeroed_slice(3);
    println!("{:?}", unsafe { some.assume_init() });
}
