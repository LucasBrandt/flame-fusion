// What type_name and size_of say of guards.
use std::cell::{Ref, RefCell, RefMut};
use std::collections::binary_heap::PeekMut;
use std::collections::BinaryHeap;
use std::any::type_name;
use std::mem::{size_of, align_of};
use std::sync::{Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};
fn name_of<T: ?Sized>(_: &T) -> &'static str { type_name::<T>() }
fn sz<T>() { println!("{} {} {} {} {}", type_name::<T>(), size_of::<T>(), align_of::<T>(), size_of::<Option<T>>(), size_of::<Option<Option<T>>>()); }
fn main() {
    let c = RefCell::new(5u8);
    println!("{}", name_of(&c.borrow()));
    println!("{}", name_of(&c.borrow_mut()));
    let m = Mutex::new(String::new()); let w = RwLock::new(vec![1i32]);
    println!("{}", name_of(&m.lock().unwrap()));
    println!("{}", name_of(&m.lock()));
    println!("{}", name_of(&w.read().unwrap()));
    println!("{}", name_of(&w.write().unwrap()));
    let mut h = BinaryHeap::from([1, 2]);
    println!("{}", name_of(&h.peek_mut().unwrap()));
    sz::<Ref<u8>>(); sz::<RefMut<u64>>(); sz::<Ref<str>>(); sz::<RefMut<[u8]>>();
    sz::<MutexGuard<u8>>(); sz::<RwLockReadGuard<u8>>(); sz::<RwLockWriteGuard<u8>>(); sz::<PeekMut<u8>>();
    sz::<MutexGuard<[u8]>>(); sz::<RwLockReadGuard<str>>(); sz::<RwLockWriteGuard<[u8]>>();
}
