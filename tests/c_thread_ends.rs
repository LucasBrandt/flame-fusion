use std::ffi::{c_int, c_void};
#[cfg(target_vendor = "apple")] type Key = u64;
#[cfg(not(target_vendor = "apple"))] type Key = u32;
extern "C" {
    fn pthread_key_create(k: *mut Key, drop: Option<extern "C" fn(*mut c_void)>) -> c_int;
    fn pthread_key_delete(k: Key) -> c_int;
    fn pthread_setspecific(k: Key, p: *const c_void) -> c_int;
    fn pthread_getspecific(k: Key) -> *mut c_void;
}
static mut KEY: Key = 0;
extern "C" fn again(p: *mut c_void) {
    println!("again {}", p.addr());
    if p.addr() > 1 { unsafe { pthread_setspecific(KEY, std::ptr::without_provenance(p.addr() - 1)); } }
}
extern "C" fn unbox(p: *mut c_void) { println!("{:?}", unsafe { Box::from_raw(p as *mut String) }); }
struct Bye; impl Drop for Bye { fn drop(&mut self) { println!("bye"); } }
thread_local! { static BYE: Bye = Bye; }
fn main() {
    unsafe {
        let (mut a, mut b, mut none, mut gone) = (0, 0, 0, 0);
        println!("{} {}", pthread_key_create(&mut a, Some(again)), pthread_key_create(&mut b, Some(unbox)));
        println!("{} {}", pthread_key_create(&mut none, None), pthread_key_create(&mut gone, Some(again)));
        KEY = a;
        println!("{} {}", pthread_getspecific(a).is_null(), pthread_setspecific(a, std::ptr::without_provenance(9)));
        std::thread::Builder::new().name("t".to_string()).spawn(move || {
            println!("{}", pthread_getspecific(a).is_null());
            pthread_setspecific(a, std::ptr::without_provenance(3));
            pthread_setspecific(b, Box::into_raw(Box::new("boxed".to_string())).cast());
            pthread_setspecific(none, std::ptr::without_provenance(5));
            pthread_setspecific(gone, std::ptr::without_provenance(6));
            println!("{} {}", pthread_getspecific(gone).addr(), pthread_key_delete(gone));
            BYE.with(|_| println!("end"));
        }).unwrap().join().unwrap();
        println!("{} {}", pthread_getspecific(a).addr(), pthread_setspecific(gone, std::ptr::null()) != 0);
    }
}
