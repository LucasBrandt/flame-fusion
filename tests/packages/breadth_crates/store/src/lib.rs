//! Keeps closures the way crossbeam-epoch does: in place if they are small, else in a Box.
use std::mem::{align_of, size_of, MaybeUninit};

type Room = [usize; 3];

pub struct Deferred {
    call: unsafe fn(*mut u8),
    data: MaybeUninit<Room>,
}

impl Deferred {
    pub fn new<F: FnOnce()>(f: F) -> Self {
        let mut data = MaybeUninit::<Room>::uninit();
        unsafe {
            if size_of::<F>() <= size_of::<Room>() && align_of::<F>() <= align_of::<Room>() {
                std::ptr::write(data.as_mut_ptr().cast::<F>(), f);
                unsafe fn call<F: FnOnce()>(raw: *mut u8) {
                    let f: F = std::ptr::read(raw.cast::<F>());
                    f();
                }
                Deferred { call: call::<F>, data }
            } else {
                std::ptr::write(data.as_mut_ptr().cast::<Box<F>>(), Box::new(f));
                unsafe fn call<F: FnOnce()>(raw: *mut u8) {
                    let b: Box<F> = std::ptr::read(raw.cast::<Box<F>>());
                    (*b)();
                }
                Deferred { call: call::<F>, data }
            }
        }
    }

    pub fn call(mut self) {
        unsafe { (self.call)(self.data.as_mut_ptr().cast::<u8>()) }
    }
}

pub fn about() -> (&'static str, &'static str) {
    (env!("STORE_KNOWS"), env!("STORE_LINKS"))
}

// A step of `Buf` is a step for whoever holds one, too.
pub trait Text {
    fn text(&self) -> String;
}

impl Text for std::fs::File {
    fn text(&self) -> String {
        "a file".to_string()
    }
}
