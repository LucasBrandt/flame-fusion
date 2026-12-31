use std::sync::atomic::{AtomicUsize, Ordering};
use std::mem::MaybeUninit;
struct Slot<T> { stamp: AtomicUsize, msg: MaybeUninit<T> }
struct Chan<T> { buffer: Box<[Slot<T>]> }
impl<T> Chan<T> {
    fn new(cap: usize) -> Chan<T> {
        let buffer: Box<[Slot<T>]> = (0..cap).map(|i| Slot { stamp: AtomicUsize::new(i), msg: MaybeUninit::uninit() }).collect();
        Chan { buffer }
    }
}
fn main() {
    let mut c = Chan::<u32>::new(3);
    for s in c.buffer.iter_mut() { let n = s.stamp.load(Ordering::SeqCst) as u32; s.msg.write(n * 10); s.stamp.store(7, Ordering::SeqCst); }
    for s in c.buffer.iter() { println!("{} {}", s.stamp.load(Ordering::SeqCst), unsafe { s.msg.as_ptr().read() }); }
    let p = c.buffer.as_ptr();
    println!("{}", unsafe { (*p.add(1)).msg.assume_init_ref() });
}
