// Atomics and cells over numbers that lie in memory as something else.
use std::any::Any;
use std::cell::{Cell, UnsafeCell};
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::SeqCst};
struct Wide(UnsafeCell<u128>);
impl Wide {
    fn parts(&self) -> &[AtomicU64; 2] { unsafe { &*(self.0.get() as *const [AtomicU64; 2]) } }
    fn put(&self, x: u128) { self.parts()[0].store(x as u64, SeqCst); self.parts()[1].store((x >> 64) as u64, SeqCst); }
    fn get(&self) -> u128 { self.parts()[0].load(SeqCst) as u128 | (self.parts()[1].load(SeqCst) as u128) << 64 }
}
fn take<T: 'static, K: 'static>(k: K) -> Result<T, K> {
    let mut k = Some(k);
    if let Some(k) = <dyn Any>::downcast_mut::<Option<T>>(&mut k) { Ok(k.take().unwrap()) } else { Err(k.unwrap()) }
}
fn main() {
    let w = Wide(UnsafeCell::new(5));
    w.put(u128::MAX - 3);
    println!("{} {}", w.get(), unsafe { *w.0.get() });
    let mut words = [1u64, 2];
    let halves = unsafe { &*(&mut words as *mut [u64; 2] as *const [AtomicU32; 4]) };
    println!("{}", halves[2].fetch_add(7, SeqCst));
    let c = unsafe { &*(&words[0] as *const u64 as *const [Cell<u16>; 4]) };
    println!("{} {:?}", c[0].get(), words);
    println!("{:?} {:?} {}", take::<i32, _>(5), take::<i32, _>("x"), <dyn Any>::is::<i32>(&3));
}
