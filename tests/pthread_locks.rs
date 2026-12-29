// C's own locks, shared by threads. What is in them is C's business; that they work is not.
use std::cell::UnsafeCell;
use std::ffi::c_void;
use std::sync::Arc;
use std::thread;

#[repr(C, align(16))]
struct Raw([u8; 64]);
unsafe extern "C" {
    fn pthread_mutex_init(m: *mut Raw, attr: *const c_void) -> i32;
    fn pthread_mutex_lock(m: *mut Raw) -> i32;
    fn pthread_mutex_trylock(m: *mut Raw) -> i32;
    fn pthread_mutex_unlock(m: *mut Raw) -> i32;
    fn pthread_mutex_destroy(m: *mut Raw) -> i32;
    fn pthread_cond_init(c: *mut Raw, attr: *const c_void) -> i32;
    fn pthread_cond_wait(c: *mut Raw, m: *mut Raw) -> i32;
    fn pthread_cond_signal(c: *mut Raw) -> i32;
    fn pthread_cond_destroy(c: *mut Raw) -> i32;
}
struct Gate { lock: UnsafeCell<Raw>, bell: UnsafeCell<Raw>, open: UnsafeCell<u32> }
unsafe impl Send for Gate {}
unsafe impl Sync for Gate {}
impl Gate {
    fn new() -> Arc<Gate> {
        let g = Arc::new(Gate { lock: UnsafeCell::new(Raw([0; 64])), bell: UnsafeCell::new(Raw([0; 64])), open: UnsafeCell::new(0) });
        let r = unsafe { (pthread_mutex_init(g.lock.get(), std::ptr::null()), pthread_cond_init(g.bell.get(), std::ptr::null())) };
        println!("{r:?}");
        g
    }
}
impl Drop for Gate {
    fn drop(&mut self) {
        println!("{:?}", unsafe { (pthread_mutex_destroy(self.lock.get()), pthread_cond_destroy(self.bell.get())) });
    }
}

fn main() {
    let gate = Gate::new();
    let other = gate.clone();
    let t = thread::spawn(move || unsafe {
        for _ in 0..3 {
            pthread_mutex_lock(other.lock.get());
            *other.open.get() += 1;
            pthread_cond_signal(other.bell.get());
            pthread_mutex_unlock(other.lock.get());
        }
    });
    unsafe {
        pthread_mutex_lock(gate.lock.get());
        while *gate.open.get() < 3 {
            pthread_cond_wait(gate.bell.get(), gate.lock.get());
        }
        println!("open {}", *gate.open.get());
        let same = gate.clone();
        println!("busy {}", thread::spawn(move || pthread_mutex_trylock(same.lock.get()) != 0).join().unwrap());
        pthread_mutex_unlock(gate.lock.get());
        println!("free {}", pthread_mutex_trylock(gate.lock.get()));
        println!("{}", pthread_mutex_unlock(gate.lock.get()));
    }
    t.join().unwrap();
}
