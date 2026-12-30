use std::cell::UnsafeCell;
#[repr(C)]
#[derive(Default)]
struct Node { meta: UnsafeCell<usize>, value: usize }
fn main() {
    unsafe {
        let a = Box::into_raw(Box::new(Node::default()));
        *UnsafeCell::raw_get(a.cast::<UnsafeCell<usize>>()) = 2;
        *UnsafeCell::raw_get(&raw const (*a).meta) += 5;
        println!("{} {}", *(*a).meta.get(), (*a).value);
        drop(Box::from_raw(a));
    }
}
