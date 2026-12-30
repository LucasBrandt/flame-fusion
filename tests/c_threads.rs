use std::ffi::{c_int, c_void};
use std::cell::UnsafeCell;
const PTHREAD_MUTEX_ERRORCHECK: c_int = if cfg!(target_vendor = "apple") { 1 } else { 2 };
const PTHREAD_MUTEX_RECURSIVE: c_int = 3 - PTHREAD_MUTEX_ERRORCHECK;
#[repr(C)] struct Lock(i64, [u8; 192]);
#[repr(C)] struct Attr(i64, [u8; 56]);
type Id = usize;
extern "C" {
    fn pthread_mutexattr_init(a: *mut Attr) -> c_int;
    fn pthread_mutexattr_settype(a: *mut Attr, k: c_int) -> c_int;
    fn pthread_mutex_init(m: *mut Lock, a: *const Attr) -> c_int;
    fn pthread_mutex_lock(m: *mut Lock) -> c_int;
    fn pthread_mutex_trylock(m: *mut Lock) -> c_int;
    fn pthread_mutex_unlock(m: *mut Lock) -> c_int;
    fn pthread_rwlock_init(m: *mut Lock, a: *const c_void) -> c_int;
    fn pthread_rwlock_rdlock(m: *mut Lock) -> c_int;
    fn pthread_rwlock_wrlock(m: *mut Lock) -> c_int;
    fn pthread_rwlock_tryrdlock(m: *mut Lock) -> c_int;
    fn pthread_rwlock_trywrlock(m: *mut Lock) -> c_int;
    fn pthread_rwlock_unlock(m: *mut Lock) -> c_int;
    fn pthread_rwlock_destroy(m: *mut Lock) -> c_int;
    fn pthread_create(t: *mut Id, a: *const c_void, f: extern "C" fn(*mut c_void) -> *mut c_void, x: *mut c_void) -> c_int;
    fn pthread_join(t: Id, out: *mut *mut c_void) -> c_int;
    fn pthread_detach(t: Id) -> c_int;
    fn pthread_self() -> Id;
    fn pthread_equal(a: Id, b: Id) -> c_int;
}
struct Shared { lock: UnsafeCell<Lock>, rw: UnsafeCell<Lock>, n: UnsafeCell<i32>, id: UnsafeCell<Id> }
unsafe impl Sync for Shared {}
struct Bye(&'static str);
impl Drop for Bye { fn drop(&mut self) { println!("bye {}", self.0); } }
thread_local! { static BYE: Bye = Bye("local"); }
extern "C" fn work(p: *mut c_void) -> *mut c_void {
    unsafe {
        let s = &*(p as *const Shared);
        *s.id.get() = pthread_self();
        println!("busy {}", pthread_mutex_trylock(s.lock.get()) != 0);
        BYE.with(|b| println!("has {}", b.0));
        println!("rw {} {}", pthread_rwlock_tryrdlock(s.rw.get()) != 0, pthread_rwlock_trywrlock(s.rw.get()) != 0);
        *s.n.get() += 1;
        s.n.get() as *mut c_void
    }
}
extern "C" fn add(p: *mut c_void) -> *mut c_void {
    let s = unsafe { &*(p as *const Shared) };
    for _ in 0..200 { unsafe {
        pthread_mutex_lock(s.lock.get());
        let n = *s.n.get();
        if n % 50 == 0 { std::thread::yield_now(); }
        *s.n.get() = n + 1;
        pthread_mutex_unlock(s.lock.get());
    } }
    std::ptr::null_mut()
}
fn main() {
    unsafe {
        let mut a: Attr = std::mem::zeroed();
        println!("{} {}", pthread_mutexattr_init(&mut a), pthread_mutexattr_settype(&mut a, 99));
        let s = Shared { lock: UnsafeCell::new(std::mem::zeroed()), rw: UnsafeCell::new(std::mem::zeroed()), n: UnsafeCell::new(0), id: UnsafeCell::new(0) };
        for kind in [PTHREAD_MUTEX_ERRORCHECK, PTHREAD_MUTEX_RECURSIVE] {
            pthread_mutexattr_settype(&mut a, kind);
            let m = s.lock.get();
            println!("{} {} {} {}", pthread_mutex_init(m, &a), pthread_mutex_lock(m), pthread_mutex_lock(m), pthread_mutex_trylock(m));
            println!("{} {} {} {}", pthread_mutex_unlock(m), pthread_mutex_unlock(m), pthread_mutex_unlock(m), pthread_mutex_unlock(m));
        }
        pthread_mutex_init(s.lock.get(), std::ptr::null());
        let rw = s.rw.get();
        println!("{} {} {}", pthread_rwlock_init(rw, std::ptr::null()), pthread_rwlock_rdlock(rw), pthread_rwlock_tryrdlock(rw));
        println!("{} {} {}", pthread_rwlock_trywrlock(rw), pthread_rwlock_unlock(rw), pthread_rwlock_unlock(rw));
        println!("{} {} {} {} {}", pthread_rwlock_wrlock(rw), pthread_rwlock_tryrdlock(rw), pthread_rwlock_trywrlock(rw), pthread_rwlock_rdlock(rw), pthread_rwlock_wrlock(rw));
        pthread_mutex_lock(s.lock.get());
        let (mut t, mut out) = (0, std::ptr::null_mut());
        println!("{}", pthread_create(&mut t, std::ptr::null(), work, &s as *const _ as *mut c_void));
        println!("{}", pthread_join(t, &mut out));
        println!("{} {}", *(out as *const i32), out == s.n.get() as *mut c_void);
        println!("{} {}", pthread_equal(t, *s.id.get()) != 0, pthread_equal(t, pthread_self()));
        println!("{} {} {}", pthread_mutex_unlock(s.lock.get()), pthread_rwlock_unlock(rw), pthread_rwlock_destroy(rw));
        let mut all = [0; 4];
        for t in &mut all { pthread_create(t, std::ptr::null(), add, &raw const s as *mut c_void); }
        for t in all { print!("{} ", pthread_join(t, std::ptr::null_mut())); }
        println!("{}", *s.n.get());
        let mut t = 0;
        pthread_create(&mut t, std::ptr::null(), add, &raw const s as *mut c_void);
        println!("{}", pthread_detach(t));
        while { pthread_mutex_lock(s.lock.get()); let n = *s.n.get(); pthread_mutex_unlock(s.lock.get()); n < 1001 } { std::thread::yield_now(); }
        println!("done");
    }
}
